//! TeaSup service library: QUIC server with pinned mutual auth and command dispatch.

use std::net::SocketAddr;
use std::path::PathBuf;

use prost::Message;
use teasup_common::{limits::CONTROL_MAX, Error, Result};
use teasup_crypto::{store, Identity, TlsIdentity};
use teasup_protocol::{action, module, Envelope};
use teasup_transport::{framing, server_endpoint};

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
        (module::SYSTEM, "hello") => (0, "auth.ok".into(), b"ok".to_vec()),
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

fn encode(env: &Envelope) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    env.encode(&mut buf).map_err(|e| Error::Protocol(e.to_string()))?;
    Ok(buf)
}

fn decode(bytes: &[u8]) -> Result<Envelope> {
    Envelope::decode(bytes).map_err(|e| Error::Protocol(e.to_string()))
}

/// Serve one QUIC connection: read request envelopes and write responses.
pub async fn serve_connection(conn: quinn::Connection) {
    serve(conn, None).await
}

async fn serve(conn: quinn::Connection, session: Option<u32>) {
    while let Ok((mut send, mut recv)) = conn.accept_bi().await {
        {
            let conn2 = conn.clone();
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
                if let Some(sid) = session {
                    if env.module == module::CAPTURE
                        && env.action == action::START
                        && matches!(env.body, Some(teasup_protocol::pb::envelope::Body::Request(_)))
                    {
                        monitor::relay(conn2, send, env, sid).await;
                        return;
                    }
                }
                let resp = dispatch(&env, &payload);
                if let Ok(out) = encode(&resp) {
                    let _ = framing::write_frame(&mut send, &out, CONTROL_MAX).await;
                    let _ = send.finish();
                }
            });
        }
    }
}

/// Run the QUIC service loop until the process is terminated.
pub async fn run(cfg: ServiceConfig) -> Result<()> {
    listen(cfg, None).await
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
    listen(cfg, Some(sid)).await
}

async fn listen(cfg: ServiceConfig, session: Option<u32>) -> Result<()> {
    let (service_id, master_id) = load_identities(&cfg.keys_dir)?;
    let service_tls = TlsIdentity::from_identity(&service_id)?;
    let master_tls = TlsIdentity::from_identity(&master_id)?;

    let ep = server_endpoint(cfg.listen, &service_tls, &master_tls.cert_der)?;
    tracing::info!(addr = %ep.local_addr().unwrap(), "teasup-service listening");

    while let Some(incoming) = ep.accept().await {
        if let Ok(conn) = incoming.await {
            tracing::info!(peer = %conn.remote_address(), "client connected");
            tokio::spawn(serve(conn, session));
        }
    }
    Ok(())
}

pub mod svc;
