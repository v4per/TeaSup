//! Session worker: connects to the privileged service over a named pipe and
//! executes only the session-scoped modules on its allow-list.

use teasup_common::{Error, Result};
use teasup_ipc::{pipe_name, recv_frame, send_frame};
use teasup_protocol::{action, module, Envelope, IpcFrame};

/// Session-scoped modules the worker is allowed to handle. Host-level
/// modules (usb, network, terminal, power, traffic) never run here.
pub fn is_allowed(module_name: &str) -> bool {
    matches!(
        module_name,
        module::CAPTURE
            | module::INPUT
            | module::CLIPBOARD
            | module::CHAT
            | module::DEMO
            | module::CLASSROOM
            | module::DESKTOP
            | module::FILES
            | module::WINDOWS
    )
}

/// Module manager: dispatch a request envelope for an allowed module.
pub fn dispatch(env: &Envelope, payload: &[u8]) -> Envelope {
    let (code, msg, body): (i32, String, Vec<u8>) = if !is_allowed(&env.module) {
        (
            -1,
            format!("module not allowed in worker: {}", env.module),
            Vec::new(),
        )
    } else {
        match (env.module.as_str(), env.action.as_str()) {
            (module::CAPTURE, action::START) => (0, "started".into(), env.action.as_bytes().to_vec()),
            (module::INPUT, action::STATE) => (0, "idle".into(), b"idle".to_vec()),
            (_, action::PING) => (0, "pong".into(), b"pong".to_vec()),
            _ => (0, "ok".into(), payload.to_vec()),
        }
    };
    let mut resp = teasup_protocol::response(&env.request_id, code, &msg, body);
    resp.module = env.module.clone();
    resp.action = env.action.clone();
    resp
}

/// Build the handshake `ipc.hello` frame that carries the session id and token.
pub fn hello_frame(session_id: u32, token: &str) -> IpcFrame {
    let mut env = teasup_protocol::request(module::SYSTEM, action::HELLO, token.as_bytes().to_vec());
    env.meta.insert("session_id".into(), session_id.to_string());
    IpcFrame {
        seq: 0,
        body: Some(teasup_protocol::pb::ipc_frame::Body::Envelope(env)),
    }
}

/// Read a token from stdin (first line).
pub fn read_token_from_stdin() -> Option<String> {
    use std::io::BufRead;
    let stdin = std::io::stdin();
    let mut line = String::new();
    stdin.lock().read_line(&mut line).ok()?;
    let t = line.trim().to_string();
    if t.is_empty() {
        None
    } else {
        Some(t)
    }
}

/// Connection parameters for the worker.
#[derive(Clone)]
pub struct WorkerConfig {
    pub session_id: u32,
    pub pipe: String,
    pub token: String,
}

impl WorkerConfig {
    pub fn default_for(session_id: u32, nonce: &str) -> Self {
        Self {
            session_id,
            pipe: pipe_name(session_id, nonce),
            token: String::new(),
        }
    }
}

/// Serve the worker connection on an already-connected pipe stream.
pub async fn serve_stream<S>(mut stream: S, cfg: &WorkerConfig) -> Result<()>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    let hello = hello_frame(cfg.session_id, &cfg.token);
    send_frame(&mut stream, &hello).await?;

    loop {
        let frame = match recv_frame(&mut stream).await {
            Ok(f) => f,
            Err(e) => {
                let _ = e;
                return Ok(());
            }
        };
        let env = match frame.body {
            Some(teasup_protocol::pb::ipc_frame::Body::Envelope(e)) => e,
            _ => continue,
        };
        let payload = match &env.body {
            Some(teasup_protocol::pb::envelope::Body::Request(r)) => r.payload.clone(),
            _ => Vec::new(),
        };
        let resp = dispatch(&env, &payload);
        let reply = IpcFrame {
            seq: frame.seq + 1,
            body: Some(teasup_protocol::pb::ipc_frame::Body::Envelope(resp)),
        };
        send_frame(&mut stream, &reply).await?;
    }
}

/// Convenience error constructor for tests/hosts.
pub fn invalid(msg: &str) -> Error {
    Error::InvalidInput(msg.to_string())
}
