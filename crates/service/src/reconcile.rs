//! Persistent input-lock state (`state.json` in the keys dir) and a supervisor
//! that keeps a session worker holding the low-level hooks, so the lock is
//! restored after a worker kill or service restart.

use crate::{monitor, session};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;
use teasup_common::{Error, Result};
use teasup_protocol::{action, module, LockMode};
use tokio::sync::Mutex;

pub struct Reconcile {
    path: PathBuf,
    session: Option<u32>,
    desired: StdMutex<Option<LockMode>>,
    held: Mutex<Option<Held>>,
    notify: tokio::sync::Notify,
}

struct Held {
    mode: LockMode,
    alive: Arc<AtomicBool>,
    _worker: session::Worker,
    _reader: tokio::task::JoinHandle<()>,
}

impl Reconcile {
    pub fn new(path: PathBuf, session: Option<u32>) -> Self {
        let desired = read_state(&path);
        Self {
            path,
            session,
            desired: StdMutex::new(desired),
            held: Mutex::new(None),
            notify: tokio::sync::Notify::new(),
        }
    }

    /// Spawn the supervisor task: re-applies the persisted lock every second
    /// when the lock worker is missing or was killed.
    pub fn spawn_supervisor(self: &Arc<Self>) -> tokio::task::JoinHandle<()> {
        let this = self.clone();
        tokio::spawn(async move {
            loop {
                this.ensure().await;
                let _ = tokio::time::timeout(Duration::from_secs(1), this.notify.notified()).await;
            }
        })
    }

    async fn ensure(&self) {
        let desired = *self.desired.lock().unwrap();
        let mut held = self.held.lock().await;
        if let Some(h) = held.as_ref() {
            if !h.alive.load(Ordering::SeqCst) || Some(h.mode) != desired {
                *held = None;
            }
        }
        if let Some(mode) = desired {
            if held.is_none() {
                match self.spawn_worker(mode).await {
                    Ok(h) => *held = Some(h),
                    Err(e) => tracing::warn!("input lock worker: {e}"),
                }
            }
        }
    }

    async fn spawn_worker(&self, mode: LockMode) -> Result<Held> {
        let sid = match self.session {
            Some(s) => s,
            None => session::active_sessions()
                .into_iter()
                .next()
                .ok_or_else(|| Error::Internal("no active session".into()))?,
        };
        let env = teasup_protocol::request(module::INPUT, action::LOCK, mode.as_str().as_bytes().to_vec());
        let (worker, mut pipe, reply) = tokio::time::timeout(
            Duration::from_secs(8),
            monitor::start(&env, sid, monitor::is_interactive()),
        )
        .await
        .map_err(|_| Error::Internal("worker timeout".into()))?
        .map_err(|e| Error::Internal(e.to_string()))?;
        match reply.body {
            Some(teasup_protocol::pb::envelope::Body::Response(ref r)) if r.code == 0 => {}
            Some(teasup_protocol::pb::envelope::Body::Response(r)) => return Err(Error::Internal(r.message)),
            _ => return Err(Error::Internal("invalid worker reply".into())),
        }
        let alive = Arc::new(AtomicBool::new(true));
        let reader_alive = alive.clone();
        let reader = tokio::spawn(async move {
            // The worker sends nothing after the lock reply; EOF/error means it died.
            while teasup_ipc::recv_frame(&mut pipe).await.is_ok() {}
            reader_alive.store(false, Ordering::SeqCst);
        });
        Ok(Held {
            mode,
            alive,
            _worker: worker,
            _reader: reader,
        })
    }

    pub async fn lock(&self, mode: LockMode) -> Result<()> {
        write_state(&self.path, mode)?;
        *self.desired.lock().unwrap() = Some(mode);
        let mut held = self.held.lock().await;
        *held = None;
        *held = Some(self.spawn_worker(mode).await?);
        self.notify.notify_one();
        Ok(())
    }

    pub async fn unlock(&self) -> Result<()> {
        clear_state(&self.path)?;
        *self.desired.lock().unwrap() = None;
        *self.held.lock().await = None;
        self.notify.notify_one();
        Ok(())
    }

    /// `unlocked`, `locked:<MODE>` (worker active) or `locked:<MODE>:pending`.
    pub async fn state(&self) -> String {
        let desired = *self.desired.lock().unwrap();
        let alive = self
            .held
            .lock()
            .await
            .as_ref()
            .is_some_and(|h| h.alive.load(Ordering::SeqCst));
        match desired {
            Some(m) if alive => format!("locked:{}", m.as_str()),
            Some(m) => format!("locked:{}:pending", m.as_str()),
            None => "unlocked".into(),
        }
    }
}

fn read_state(path: &Path) -> Option<LockMode> {
    LockMode::parse(&std::fs::read(path).ok()?)
}

fn write_state(path: &Path, mode: LockMode) -> Result<()> {
    std::fs::write(path, mode.as_str()).map_err(Error::Io)
}

fn clear_state(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(Error::Io(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("teasup-reconcile-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[tokio::test]
    async fn persisted_lock_is_restored_as_pending() {
        let dir = state_dir("restore");
        let path = dir.join("state.json");
        std::fs::write(&path, "OPAQUE").unwrap();
        let r = Reconcile::new(path.clone(), None);
        assert_eq!(r.state().await, "locked:OPAQUE:pending");
        r.unlock().await.unwrap();
        assert_eq!(r.state().await, "unlocked");
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn invalid_state_file_means_unlocked() {
        let dir = state_dir("invalid");
        let path = dir.join("state.json");
        std::fs::write(&path, "garbage").unwrap();
        let r = Reconcile::new(path, None);
        assert_eq!(r.state().await, "unlocked");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn lock_without_session_keeps_state_and_reports_pending() {
        let dir = state_dir("nosession");
        let path = dir.join("state.json");
        let r = Reconcile::new(path.clone(), Some(u32::MAX));
        // No worker binary/session: lock fails loudly, but intent persists for the supervisor.
        assert!(r.lock(LockMode::Transparent).await.is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "TRANSPARENT");
        assert_eq!(r.state().await, "locked:TRANSPARENT:pending");
        r.unlock().await.unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
