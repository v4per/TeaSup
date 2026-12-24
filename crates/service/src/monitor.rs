use super::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex as StdMutex, OnceLock};
use teasup_ipc::{pipe, pipe_name, recv_frame, recv_output, send_frame};
use teasup_protocol::{
    pb::{envelope, ipc_frame::Body},
    IpcFrame,
};
use tokio::{
    sync::{mpsc, oneshot, Semaphore},
    time::{timeout, Duration},
};
use uuid::Uuid;

/// One active capture session on this host (the preview/control connection
/// holds it until it closes); a second concurrent capture is rejected as busy.
static SLOT: Semaphore = Semaphore::const_new(1);

/// The worker owning the current capture: a command channel into its pipe and
/// pending one-shot requests awaiting an Envelope response.
struct Active {
    tx: mpsc::Sender<IpcFrame>,
    pending: StdMutex<HashMap<String, oneshot::Sender<Envelope>>>,
}

fn active_slot() -> &'static StdMutex<Option<Arc<Active>>> {
    static ACTIVE: OnceLock<StdMutex<Option<Arc<Active>>>> = OnceLock::new();
    ACTIVE.get_or_init(|| StdMutex::new(None))
}

fn set_active(active: Arc<Active>) {
    *active_slot().lock().unwrap() = Some(active);
}

fn clear_active(active: &Arc<Active>) {
    let mut slot = active_slot().lock().unwrap();
    if slot.as_ref().is_some_and(|cur| Arc::ptr_eq(cur, active)) {
        *slot = None;
    }
}

/// Clears the global slot when the capture relay ends or is cancelled.
struct ActiveGuard(Arc<Active>);
impl Drop for ActiveGuard {
    fn drop(&mut self) {
        clear_active(&self.0);
    }
}

fn error_response(env: &Envelope, msg: &str) -> Envelope {
    let mut resp = teasup_protocol::response(&env.request_id, -1, msg, vec![]);
    resp.module = env.module.clone();
    resp.action = env.action.clone();
    resp
}

/// Forward one request (e.g. `input.inject`) to the active capture worker and
/// await its response envelope.
pub async fn request(env: Envelope) -> Envelope {
    static REQ_SEQ: AtomicU64 = AtomicU64::new(1_000_000);
    let Some(active) = active_slot().lock().unwrap().clone() else {
        return error_response(&env, "no active capture session");
    };
    let (done, wait) = oneshot::channel();
    active
        .pending
        .lock()
        .unwrap()
        .insert(env.request_id.clone(), done);
    let frame = IpcFrame {
        seq: REQ_SEQ.fetch_add(1, Ordering::Relaxed),
        body: Some(Body::Envelope(env.clone())),
    };
    if active.tx.send(frame).await.is_err() {
        active.pending.lock().unwrap().remove(&env.request_id);
        return error_response(&env, "worker unavailable");
    }
    match timeout(Duration::from_secs(3), wait).await {
        Ok(Ok(resp)) => resp,
        Ok(Err(_)) => {
            active.pending.lock().unwrap().remove(&env.request_id);
            error_response(&env, "worker stopped")
        }
        Err(_) => {
            active.pending.lock().unwrap().remove(&env.request_id);
            error_response(&env, "worker timeout")
        }
    }
}

/// Start a worker in `sid` and exchange the first request. `interactive` selects
/// plain child spawn (same session) vs. WTS/winlogon spawn (Session 0 service).
pub(crate) async fn start(
    env: &Envelope,
    sid: u32,
    interactive: bool,
) -> anyhow::Result<(
    session::Worker,
    tokio::net::windows::named_pipe::NamedPipeServer,
    Envelope,
)> {
    let name = pipe_name(sid, &Uuid::new_v4().to_string());
    let token = Uuid::new_v4().to_string();
    let mut server = pipe::create_server(&name)?;
    let mut child = session::spawn_worker(sid, &name, interactive).await?;
    child.write_token(&token).await?;
    pipe::accept(&server).await?;
    let pid = pipe::client_pid(&server)?;
    anyhow::ensure!(
        pid == child.pid(),
        "worker pid mismatch: pipe {pid}, spawned {}",
        child.pid()
    );
    let Some(Body::Envelope(hello)) = recv_frame(&mut server).await?.body else {
        anyhow::bail!("missing hello")
    };
    anyhow::ensure!(
        hello.module == module::SYSTEM
            && hello.action == action::HELLO
            && hello.meta.get("session_id") == Some(&sid.to_string())
            && matches!(hello.body,Some(envelope::Body::Request(ref r)) if r.payload==token.as_bytes()),
        "invalid worker"
    );
    send_frame(
        &mut server,
        &IpcFrame {
            seq: 1,
            body: Some(Body::Envelope(env.clone())),
        },
    )
    .await?;
    let Some(Body::Envelope(reply)) = recv_frame(&mut server).await?.body else {
        anyhow::bail!("missing response")
    };
    anyhow::ensure!(reply.request_id == env.request_id, "wrong response");
    Ok((child, server, reply))
}

/// One-shot request in a short-lived worker for `sid` (e.g. `capture.monitors`).
pub async fn call(env: Envelope, sid: u32) -> Envelope {
    let interactive = is_interactive();
    match timeout(Duration::from_secs(8), start(&env, sid, interactive)).await {
        Ok(Ok((_child, _pipe, reply))) => reply,
        Ok(Err(e)) => {
            tracing::warn!("worker call failed: {e}");
            teasup_protocol::response(&env.request_id, -1, "worker unavailable", vec![])
        }
        Err(_) => teasup_protocol::response(&env.request_id, -1, "worker timeout", vec![]),
    }
}

pub async fn relay(conn: quinn::Connection, mut send: quinn::SendStream, env: Envelope, sid: u32) {
    let interactive = is_interactive();
    let stream = async {
        let permit = SLOT.try_acquire();
        let startup = if permit.is_ok() {
            match timeout(Duration::from_secs(8), start(&env, sid, interactive)).await {
                Ok(Ok(v)) => Some(v),
                err => {
                    tracing::warn!("monitor worker startup failed: {:?}", err.err());
                    None
                }
            }
        } else {
            None
        };
        let Some((_child, pipe, reply)) = startup else {
            let msg = if permit.is_err() {
                "monitor busy"
            } else {
                "worker unavailable"
            };
            let error = teasup_protocol::response(&env.request_id, -1, msg, vec![]);
            framing::write_frame(&mut send, &encode(&error)?, CONTROL_MAX).await?;
            let _ = send.finish();
            return Ok::<(), Error>(());
        };
        if !matches!(reply.body, Some(envelope::Body::Response(ref r)) if r.code == 0) {
            framing::write_frame(&mut send, &encode(&reply)?, CONTROL_MAX).await?;
            let _ = send.finish();
            return Ok(());
        }
        // Register the worker before acknowledging start so the first
        // `input.inject` sent right after the reply finds it.
        let (cmd_tx, mut cmd_rx) = mpsc::channel::<IpcFrame>(32);
        let active = Arc::new(Active {
            tx: cmd_tx,
            pending: StdMutex::new(HashMap::new()),
        });
        let _guard = ActiveGuard(active.clone());
        set_active(active.clone());
        let (mut rd, mut wr) = tokio::io::split(pipe);
        tokio::spawn(async move {
            while let Some(frame) = cmd_rx.recv().await {
                if let Err(e) = send_frame(&mut wr, &frame).await {
                    tracing::warn!("worker write: {e}");
                    break;
                }
            }
        });
        framing::write_frame(&mut send, &encode(&reply)?, CONTROL_MAX).await?;
        let _ = send.finish();
        loop {
            let frame = recv_output(&mut rd).await?;
            match frame.body {
                Some(Body::Media(media)) => {
                    teasup_transport::send_media_once(
                        &conn,
                        &media.encode_to_vec(),
                        teasup_common::limits::MEDIA_MAX,
                    )
                    .await?;
                }
                Some(Body::Envelope(resp)) => {
                    if let Some(tx) = active.pending.lock().unwrap().remove(&resp.request_id) {
                        let _ = tx.send(resp);
                    }
                }
                _ => return Err(Error::Internal("worker stopped".into())),
            }
        }
    };
    tokio::select! {
        _=conn.closed()=>{},
        result=stream=>if let Err(e)=result {tracing::warn!("monitor: {e}");conn.close(1u32.into(),b"monitor failed");}
    }
}

/// True when the service itself runs in an interactive session (`--monitor`).
pub(crate) fn is_interactive() -> bool {
    let mut sid = 0u32;
    unsafe { windows::Win32::System::RemoteDesktop::ProcessIdToSessionId(std::process::id(), &mut sid) }
        .is_ok()
        && sid != 0
}
