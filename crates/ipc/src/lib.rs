//! Local IPC between the privileged service (Session 0) and the per-session worker.
//!
//! Two channels:
//! - a named pipe carrying length-prefixed `IpcFrame` messages (control + media)
//! - a shared-memory ring buffer for bulk media frames

use std::time::Duration;

use prost::Message;
use teasup_common::{Error, Result};
use teasup_protocol::codec::{read_frame, write_frame};
use teasup_protocol::IpcFrame;
use tokio::io::{AsyncRead, AsyncWrite};

pub mod ring;
pub use ring::SharedRing;

/// Compute the deterministic pipe name for a worker session.
pub fn pipe_name(session_id: u32, nonce: &str) -> String {
    format!(r"\\.\pipe\teasup-worker-{session_id}-{nonce}")
}

/// Arbitrary but stable protocol tag for pipe messages.
pub const PIPE_FRAME_MAX: usize = teasup_common::limits::CONTROL_MAX;

/// Encode an `IpcFrame` as bytes.
pub fn encode_ipc(frame: &IpcFrame) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    prost::Message::encode(frame, &mut buf).map_err(|e| Error::Ipc(e.to_string()))?;
    Ok(buf)
}

/// Decode an `IpcFrame` from bytes.
pub fn decode_ipc(bytes: &[u8]) -> Result<IpcFrame> {
    IpcFrame::decode(bytes).map_err(|e| Error::Ipc(e.to_string()))
}

/// Write an `IpcFrame` over an async stream (length-prefixed).
pub async fn send_frame<W: AsyncWrite + Unpin>(w: &mut W, frame: &IpcFrame) -> Result<()> {
    let bytes = encode_ipc(frame)?;
    let max = if matches!(frame.body, Some(teasup_protocol::pb::ipc_frame::Body::Media(_))) {
        teasup_common::limits::MEDIA_MAX
    } else {
        PIPE_FRAME_MAX
    };
    write_frame(w, &bytes, max)
        .await
        .map_err(|e| Error::Ipc(e.to_string()))
}

/// Read an `IpcFrame` from an async stream.
pub async fn recv_frame<R: AsyncRead + Unpin>(r: &mut R) -> Result<IpcFrame> {
    let bytes = read_frame(r, PIPE_FRAME_MAX)
        .await
        .map_err(|e| Error::Ipc(e.to_string()))?;
    decode_ipc(&bytes)
}

/// Only the service receiving worker output needs the larger media limit.
pub async fn recv_output<R: AsyncRead + Unpin>(r: &mut R) -> Result<IpcFrame> {
    let bytes = read_frame(r, teasup_common::limits::MEDIA_MAX)
        .await
        .map_err(|e| Error::Ipc(e.to_string()))?;
    let frame = decode_ipc(&bytes)?;
    if bytes.len() > PIPE_FRAME_MAX
        && !matches!(frame.body, Some(teasup_protocol::pb::ipc_frame::Body::Media(_)))
    {
        return Err(Error::Ipc("oversized control".into()));
    }
    Ok(frame)
}

#[cfg(windows)]
pub mod pipe {
    use super::*;
    use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient, NamedPipeServer, ServerOptions};

    /// Create the first server-side pipe instance for `name`.
    pub fn create_server(name: &str) -> Result<NamedPipeServer> {
        // shortcut: default pipe DACL (creator + SYSTEM/Admins). Restrict explicitly to
        // SYSTEM+Administrators via a security descriptor before multi-user use.
        ServerOptions::new()
            .first_pipe_instance(true)
            .create(name)
            .map_err(|e| Error::Ipc(format!("pipe create: {e}")))
    }

    /// Wait for a client to connect to this server instance.
    pub async fn accept(server: &NamedPipeServer) -> Result<()> {
        server
            .connect()
            .await
            .map_err(|e| Error::Ipc(format!("pipe connect: {e}")))
    }

    /// Connect a client to an existing pipe, retrying until `timeout` elapses.
    pub async fn connect_client(name: &str, timeout: Duration) -> Result<NamedPipeClient> {
        let deadline = std::time::Instant::now() + timeout;
        loop {
            match ClientOptions::new().open(name) {
                Ok(client) => return Ok(client),
                Err(e) => {
                    if std::time::Instant::now() >= deadline {
                        return Err(Error::Ipc(format!("pipe open: {name}: {e}")));
                    }
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
            }
        }
    }
}

/// Create a new server instance after the current one has been consumed.
#[cfg(windows)]
pub fn create_server(name: &str) -> Result<tokio::net::windows::named_pipe::NamedPipeServer> {
    pipe::create_server(name)
}
