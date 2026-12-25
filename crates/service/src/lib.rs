//! TeaSup service library: QUIC server with pinned mutual auth and command dispatch.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use prost::Message;
use teasup_common::{limits::CONTROL_MAX, Error, Result};
use teasup_crypto::{store, Identity, TlsIdentity};
use teasup_protocol::{action, module, Envelope};
use teasup_transport::{framing, server_endpoint};

pub mod audit;
pub mod auth;
pub mod discovery;
pub mod files;
mod network;
pub mod network_recovery;
pub mod reconcile;
pub mod secure_recovery_dir;
pub mod session;
mod terminal;
mod traffic;

pub struct ServiceConfig {
    pub listen: SocketAddr,
    pub keys_dir: PathBuf,
}

impl Default for ServiceConfig {
    fn default() -> Self {
        Self {
            listen: "127.0.0.1:11100".parse().unwrap(),
            keys_dir: PathBuf::from("dev-keys"),
        }
    }
}

/// Application-level master authentication: `auth.hello` checks the master's
/// Ed25519 fingerprint against `allowed_masters.txt` (or the pinned master).
#[derive(Clone)]
pub struct Auth {
    allowed: Arc<Vec<auth::Master>>,
    pinned: String,
}

impl Auth {
    pub fn new(keys_dir: &std::path::Path, pinned_master: &Identity) -> Result<Self> {
        Ok(Self {
            allowed: Arc::new(auth::load_allowed(keys_dir)?),
            pinned: pinned_master.fingerprint(),
        })
    }

    pub fn allows(&self, fingerprint: &str) -> bool {
        auth::is_allowed(&self.allowed, &self.pinned, fingerprint)
    }

    /// Host modules (terminal, usb, firewall, power) are privileged-only.
    pub fn is_privileged(&self, fingerprint: &str) -> bool {
        auth::is_privileged(&self.allowed, &self.pinned, fingerprint)
    }
}

/// Everything privileged host modules need: master authorization + audit log.
#[derive(Clone)]
pub struct Host {
    pub auth: Auth,
    pub audit: audit::Audit,
    pub keys_dir: PathBuf,
}

/// Load or create the service + pinned master identities in `dir`.
pub fn load_identities(dir: &PathBuf) -> Result<(Identity, Identity)> {
    std::fs::create_dir_all(dir).map_err(Error::Io)?;
    let service = store::load_or_create_identity(&dir.join("service.seed").to_string_lossy())?;
    let master = store::load_or_create_identity(&dir.join("master.seed").to_string_lossy())?;
    Ok((service, master))
}

/// Dispatch one request envelope and build the response envelope.
pub fn dispatch(env: &Envelope, payload: &[u8]) -> Envelope {
    let (code, msg, body): (i32, String, Vec<u8>) = match (env.module.as_str(), env.action.as_str()) {
        (module::SYSTEM, action::PING) => (0, "pong".into(), b"pong".to_vec()),
        (module::SYSTEM, action::INFO) => (0, "info".into(), b"teasup-service".to_vec()),
        (module::SYSTEM, "sessions") => {
            let ids: Vec<String> = session::active_sessions().iter().map(u32::to_string).collect();
            (0, "sessions".into(), ids.join(",").into_bytes())
        }
        _ => (
            -1,
            format!(
                "unsupported: {}.{} ({} bytes)",
                env.module,
                env.action,
                payload.len()
            ),
            Vec::new(),
        ),
    };
    let mut resp = teasup_protocol::response(&env.request_id, code, &msg, body);
    resp.module = env.module.clone();
    resp.action = env.action.clone();
    resp
}

fn denied(env: &Envelope, msg: &str) -> Envelope {
    let mut resp = teasup_protocol::response(&env.request_id, -1, msg, Vec::new());
    resp.module = env.module.clone();
    resp.action = env.action.clone();
    resp
}

fn encode(env: &Envelope) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    env.encode(&mut buf).map_err(|e| Error::Protocol(e.to_string()))?;
    Ok(buf)
}

fn decode(bytes: &[u8]) -> Result<Envelope> {
    Envelope::decode(bytes).map_err(|e| Error::Protocol(e.to_string()))
}

async fn send_reply(send: &mut quinn::SendStream, resp: &Envelope) {
    if let Ok(out) = encode(resp) {
        let _ = framing::write_frame(send, &out, CONTROL_MAX).await;
        let _ = send.finish();
    }
}

/// Serve one QUIC connection: `auth.hello` first, then request envelopes.
///
/// Capture requests target `session` when given (`--monitor`), otherwise the
/// first active interactive session (the SCM service runs in Session 0).
pub async fn serve_connection(
    conn: quinn::Connection,
    host: Host,
    session: Option<u32>,
    lock: Arc<reconcile::Reconcile>,
) {
    let master: Arc<std::sync::Mutex<Option<String>>> = Arc::new(std::sync::Mutex::new(None));
    while let Ok((mut send, mut recv)) = conn.accept_bi().await {
        let conn2 = conn.clone();
        let host = host.clone();
        let master = master.clone();
        let lock = lock.clone();
        tokio::spawn(async move {
            let req_bytes = match framing::read_frame(&mut recv, CONTROL_MAX).await {
                Ok(b) => b,
                Err(_) => return,
            };
            let env = match decode(&req_bytes) {
                Ok(e) => e,
                Err(_) => return,
            };
            let payload = match &env.body {
                Some(teasup_protocol::pb::envelope::Body::Request(r)) => r.payload.clone(),
                _ => Vec::new(),
            };
            if env.module == module::SYSTEM && env.action == action::HELLO {
                let fp = String::from_utf8_lossy(&payload).trim().to_owned();
                let resp = if host.auth.allows(&fp) {
                    *master.lock().unwrap() = Some(fp);
                    let mut r = teasup_protocol::response(&env.request_id, 0, "auth.ok", b"ok".to_vec());
                    r.module = env.module.clone();
                    r.action = env.action.clone();
                    r
                } else {
                    tracing::warn!(peer = %conn2.remote_address(), "auth.hello: unknown master");
                    denied(&env, "AUTH_DENIED")
                };
                send_reply(&mut send, &resp).await;
                return;
            }
            let Some(master_fp) = master.lock().unwrap().clone() else {
                send_reply(&mut send, &denied(&env, "AUTH_DENIED")).await;
                return;
            };
            if env.module == module::TERMINAL
                && matches!(env.body, Some(teasup_protocol::pb::envelope::Body::Request(_)))
            {
                let resp = terminal::dispatch(&conn2, &env, &payload, &master_fp, &host).await;
                send_reply(&mut send, &resp).await;
                return;
            }
            if env.module == module::NETWORK
                && matches!(env.body, Some(teasup_protocol::pb::envelope::Body::Request(_)))
            {
                let resp = network::dispatch(&conn2, &env, &payload, &master_fp, &host).await;
                send_reply(&mut send, &resp).await;
                return;
            }
            if env.module == module::TRAFFIC
                && matches!(env.body, Some(teasup_protocol::pb::envelope::Body::Request(_)))
            {
                let resp = traffic::dispatch(&conn2, &env, &payload, &master_fp, &host).await;
                send_reply(&mut send, &resp).await;
                return;
            }
            if env.module == module::FILES
                && matches!(env.body, Some(teasup_protocol::pb::envelope::Body::Request(_)))
            {
                if !host.auth.is_privileged(&master_fp) {
                    host.audit.record(&master_fp, "files.distribute", "denied");
                    send_reply(&mut send, &denied(&env, "forbidden: privileged master required")).await;
                    return;
                }
                if env.action != "distribute" {
                    send_reply(&mut send, &denied(&env, "unsupported file action")).await;
                    return;
                }
                files::serve(env, &master_fp, &host, session, &mut send, &mut recv).await;
                return;
            }
            if env.module == module::INPUT
                && matches!(env.body, Some(teasup_protocol::pb::envelope::Body::Request(_)))
            {
                let resp = input_dispatch(&env, &payload, &lock).await;
                send_reply(&mut send, &resp).await;
                return;
            }
            if env.module == module::CAPTURE
                && matches!(env.body, Some(teasup_protocol::pb::envelope::Body::Request(_)))
                && (env.action == action::START || env.action == action::MONITORS)
            {
                // SCM runs in Session 0 and gets `session = None`; pick the active
                // interactive session on each request (class PCs have one).
                let sid = session.or_else(|| session::active_sessions().into_iter().next());
                let Some(sid) = sid else {
                    let mut resp =
                        teasup_protocol::response(&env.request_id, -1, "no active session", vec![]);
                    resp.module = env.module.clone();
                    resp.action = env.action.clone();
                    send_reply(&mut send, &resp).await;
                    return;
                };
                if env.action == action::START {
                    monitor::relay(conn2, send, env, sid).await;
                    return;
                }
                let resp = monitor::call(env, sid).await;
                send_reply(&mut send, &resp).await;
                return;
            }
            let resp = dispatch(&env, &payload);
            send_reply(&mut send, &resp).await;
        });
    }
}

/// Route `input.*`: `inject` goes to the active capture worker, while
/// `lock`/`unlock`/`state` are owned by the persistent lock supervisor.
async fn input_dispatch(env: &Envelope, payload: &[u8], lock: &reconcile::Reconcile) -> Envelope {
    use teasup_protocol::LockMode;
    let routed = |mut resp: Envelope| {
        resp.module = env.module.clone();
        resp.action = env.action.clone();
        resp
    };
    match env.action.as_str() {
        action::INJECT => monitor::request(env.clone()).await,
        action::LOCK => match LockMode::parse(payload) {
            Some(mode) => match lock.lock(mode).await {
                Ok(()) => routed(teasup_protocol::response(
                    &env.request_id,
                    0,
                    "locked",
                    lock.state().await.into_bytes(),
                )),
                Err(e) => routed(teasup_protocol::response(
                    &env.request_id,
                    -1,
                    &e.to_string(),
                    vec![],
                )),
            },
            None => routed(teasup_protocol::response(
                &env.request_id,
                -1,
                "expected TRANSPARENT or OPAQUE",
                vec![],
            )),
        },
        action::UNLOCK => match lock.unlock().await {
            Ok(()) => routed(teasup_protocol::response(
                &env.request_id,
                0,
                "unlocked",
                b"unlocked".to_vec(),
            )),
            Err(e) => routed(teasup_protocol::response(
                &env.request_id,
                -1,
                &e.to_string(),
                vec![],
            )),
        },
        action::STATE => {
            let state = lock.state().await;
            routed(teasup_protocol::response(
                &env.request_id,
                0,
                "state",
                state.into_bytes(),
            ))
        }
        _ => routed(teasup_protocol::response(
            &env.request_id,
            -1,
            "unsupported input action",
            vec![],
        )),
    }
}

/// Run the QUIC service loop until the process is terminated.
pub async fn run(cfg: ServiceConfig) -> Result<()> {
    listen(cfg, None, None).await
}

#[cfg(feature = "service")]
async fn run_with_ready(cfg: ServiceConfig, ready: tokio::sync::oneshot::Sender<()>) -> Result<()> {
    listen(cfg, None, Some(ready)).await
}

#[cfg(feature = "service")]
async fn run_scm(cfg: ServiceConfig, ready: tokio::sync::oneshot::Sender<()>) -> Result<()> {
    let secure = tokio::task::spawn_blocking(|| -> std::io::Result<_> {
        let directory = secure_recovery_dir::SecureRecoveryDir::open_or_create()?;
        let lifecycle = directory.lock_lifecycle()?;
        if directory.created() {
            network_recovery::GenerationStore::initialize(directory.path())?;
        }
        let mut store = network_recovery::GenerationStore::open(directory.path())?;
        network_recovery::recover_guarded_if_pending(
            &directory.path().join("network-recovery.dpapi"),
            &mut network_recovery::windows_backend::WindowsRestore,
            &mut store,
        )?;
        Ok((directory, lifecycle))
    })
    .await
    .map_err(|error| Error::Internal(format!("recovery initialization task: {error}")))?
    .map_err(Error::Io)?;
    // Keep the protected directory handle open until the service stops.
    let result = run_with_ready(cfg, ready).await;
    drop(secure);
    result
}

#[cfg(feature = "network-stand")]
pub async fn run_network_stand() -> Result<()> {
    network::run_stand().await
}

mod monitor;
pub async fn run_interactive(cfg: ServiceConfig) -> Result<()> {
    let mut sid = 0;
    // SAFETY: sid points to a live u32 for the duration of this synchronous call.
    unsafe { windows::Win32::System::RemoteDesktop::ProcessIdToSessionId(std::process::id(), &mut sid) }
        .map_err(|e| Error::Internal(e.to_string()))?;
    if sid == 0 {
        return Err(Error::InvalidInput("monitor requires interactive session".into()));
    }
    listen(cfg, Some(sid), None).await
}

async fn listen(
    cfg: ServiceConfig,
    session: Option<u32>,
    ready: Option<tokio::sync::oneshot::Sender<()>>,
) -> Result<()> {
    let recovery_path = cfg.keys_dir.join("network-recovery.dpapi");
    // DPAPI authenticates contents for this account, but does not stop replay
    // of an old journal from a user-writable directory. Fail closed until the
    // journal location and anti-replay guarantees are enforced.
    match std::fs::symlink_metadata(&recovery_path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(Error::Io(error)),
        Ok(_) => {
            return Err(Error::Internal(
                "pending network recovery: secure journal storage and operator recovery required".into(),
            ))
        }
    }
    let (service_id, master_id) = load_identities(&cfg.keys_dir)?;
    let auth = Auth::new(&cfg.keys_dir, &master_id)?;
    let service_tls = TlsIdentity::from_identity(&service_id)?;
    let master_tls = TlsIdentity::from_identity(&master_id)?;

    let ep = server_endpoint(cfg.listen, &service_tls, &master_tls.cert_der)?;
    let bound = ep.local_addr().unwrap_or(cfg.listen);
    tracing::info!(addr = %bound, "teasup-service listening");

    let _mdns = if bound.ip().is_loopback() {
        None
    } else {
        let ann = discovery::announcement(&service_id.fingerprint(), bound.port());
        match discovery::start(&ann) {
            Ok(d) => d,
            Err(e) => {
                tracing::warn!("{e}");
                None
            }
        }
    };

    let lock = Arc::new(reconcile::Reconcile::new(
        cfg.keys_dir.join("state.json"),
        session,
    ));
    lock.spawn_supervisor();

    let host = Host {
        auth,
        audit: audit::Audit::new(&cfg.keys_dir),
        keys_dir: cfg.keys_dir.clone(),
    };

    if let Some(ready) = ready {
        let _ = ready.send(());
    }

    while let Some(incoming) = ep.accept().await {
        if let Ok(conn) = incoming.await {
            tracing::info!(peer = %conn.remote_address(), "client connected");
            tokio::spawn(serve_connection(conn, host.clone(), session, lock.clone()));
        }
    }
    Ok(())
}

pub mod svc;

#[cfg(all(test, feature = "service"))]
mod service_start_tests {
    use super::*;

    #[tokio::test]
    async fn pending_recovery_never_signals_ready() {
        let dir = std::env::temp_dir().join(format!("teasup-start-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("network-recovery.dpapi"), b"pending").unwrap();
        let cfg = ServiceConfig {
            listen: "127.0.0.1:0".parse().unwrap(),
            keys_dir: dir.clone(),
        };
        let (sender, receiver) = tokio::sync::oneshot::channel();
        let result = run_with_ready(cfg, sender).await;
        assert!(result.is_err());
        assert!(receiver.await.is_err());
        std::fs::remove_file(dir.join("network-recovery.dpapi")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[tokio::test]
    async fn ready_is_sent_after_service_binds() {
        let dir = std::env::temp_dir().join(format!("teasup-start-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let cfg = ServiceConfig {
            listen: "127.0.0.1:0".parse().unwrap(),
            keys_dir: dir.clone(),
        };
        let (sender, receiver) = tokio::sync::oneshot::channel();
        let task = tokio::spawn(run_with_ready(cfg, sender));
        tokio::time::timeout(std::time::Duration::from_secs(10), receiver)
            .await
            .expect("startup timed out")
            .expect("service exited before readiness");
        task.abort();
        let _ = task.await;
        std::fs::remove_dir_all(dir).unwrap();
    }
}
