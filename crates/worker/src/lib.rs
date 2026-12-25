//! Session worker: connects to the privileged service over a named pipe and
//! executes only the session-scoped modules on its allow-list.

mod classroom;
#[cfg(windows)]
pub mod files;
mod input;
mod lock;
mod monitor;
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
            (module::CAPTURE, action::START) => match monitor::Options::parse(payload) {
                Ok(_) => (0, "started".into(), Vec::new()),
                Err(e) => (-1, e.to_string(), Vec::new()),
            },
            (module::INPUT, action::INJECT) => match input::inject(payload) {
                Ok(()) => (0, "ok".into(), Vec::new()),
                Err(e) => (-1, e.to_string(), Vec::new()),
            },
            (module::INPUT, action::LOCK) => match teasup_protocol::LockMode::parse(payload) {
                Some(mode) => match lock::lock(mode) {
                    Ok(()) => (0, "locked".into(), lock::state_text().into_bytes()),
                    Err(e) => (-1, e.to_string(), Vec::new()),
                },
                None => (-1, "expected TRANSPARENT or OPAQUE".into(), Vec::new()),
            },
            (module::INPUT, action::UNLOCK) => {
                lock::unlock();
                (0, "unlocked".into(), b"unlocked".to_vec())
            }
            (module::INPUT, action::STATE) => (0, "state".into(), lock::state_text().into_bytes()),
            (module::CAPTURE, action::MONITORS) => {
                let text = teasup_capture::monitors()
                    .iter()
                    .map(|m| {
                        format!(
                            "{}|{}|{}|{}|{}|{}|{}",
                            m.index,
                            m.width,
                            m.height,
                            m.x,
                            m.y,
                            u8::from(m.primary),
                            m.name
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                (0, "monitors".into(), text.into_bytes())
            }
            (module::CAPTURE, _) => (-1, "unsupported capture action".into(), Vec::new()),
            (module::FILES, _) => (-1, "file transfer unavailable".into(), Vec::new()),
            (module::CLASSROOM, _) => (-1, "classroom requires a session".into(), Vec::new()),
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

    let (mut reader, mut writer) = tokio::io::split(stream);
    let (tx, mut rx) = tokio::sync::mpsc::channel::<IpcFrame>(1);
    let commands = async {
        let mut capture = None;
        let mut classroom = classroom::Classroom::default();
        loop {
            let frame = match recv_frame(&mut reader).await {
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
            let mut resp = if env.module == module::CLASSROOM {
                classroom.dispatch(&env, &payload)
            } else {
                dispatch(&env, &payload)
            };
            let mut start = None;
            if env.module == module::CAPTURE {
                match env.action.as_str() {
                    action::START if capture.is_some() => {
                        resp = teasup_protocol::response(&env.request_id, -1, "busy", vec![])
                    }
                    action::START => start = monitor::Options::parse(&payload).ok(),
                    action::STOP => {
                        capture.take();
                    }
                    _ => {}
                }
            }
            let reply = IpcFrame {
                seq: frame.seq + 1,
                body: Some(teasup_protocol::pb::ipc_frame::Body::Envelope(resp)),
            };
            tx.send(reply).await.map_err(|_| invalid("writer closed"))?;
            if let Some(opts) = start {
                capture = Some(monitor::spawn(opts, tx.clone()));
            }
        }
    };
    let output = async {
        while let Some(frame) = rx.recv().await {
            send_frame(&mut writer, &frame).await?;
            if frame.body.is_none() {
                return Err(invalid("capture failed"));
            }
        }
        Ok(())
    };
    tokio::select! { r=commands=>r,r=output=>r }
}

/// Convenience error constructor for tests/hosts.
pub fn invalid(msg: &str) -> Error {
    Error::InvalidInput(msg.to_string())
}
