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
/// File framing has bounded protobuf overhead in addition to the chunk limit.
pub const PIPE_FILE_FRAME_MAX: usize = teasup_common::limits::FILE_CHUNK + PIPE_FRAME_MAX;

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
    if let Some(teasup_protocol::pb::ipc_frame::Body::File(file)) = &frame.body {
        validate_file_frame(file)?;
    }
    let bytes = encode_ipc(frame)?;
    let max = match frame.body {
        Some(teasup_protocol::pb::ipc_frame::Body::Media(_)) => teasup_common::limits::MEDIA_MAX,
        Some(teasup_protocol::pb::ipc_frame::Body::File(_)) => PIPE_FILE_FRAME_MAX,
        _ => PIPE_FRAME_MAX,
    };
    write_frame(w, &bytes, max)
        .await
        .map_err(|e| Error::Ipc(e.to_string()))
}

/// Read a dedicated file channel. Oversized envelopes and media are rejected.
pub async fn recv_file<R: AsyncRead + Unpin>(r: &mut R) -> Result<IpcFrame> {
    let bytes = read_frame(r, PIPE_FILE_FRAME_MAX)
        .await
        .map_err(|e| Error::Ipc(e.to_string()))?;
    let frame = decode_ipc(&bytes)?;
    match &frame.body {
        Some(teasup_protocol::pb::ipc_frame::Body::File(file)) => validate_file_frame(file)?,
        _ => return Err(Error::Ipc("expected file frame".into())),
    }
    Ok(frame)
}

fn validate_file_frame(file: &teasup_protocol::FileFrame) -> Result<()> {
    use teasup_protocol::pb::file_frame::Kind;
    match &file.kind {
        Some(Kind::Chunk(chunk)) if chunk.data.len() > teasup_common::limits::FILE_CHUNK => {
            Err(Error::Ipc("file chunk too large".into()))
        }
        None => Err(Error::Ipc("empty file frame".into())),
        _ => Ok(()),
    }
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
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::AsRawHandle;
    use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient, NamedPipeServer, ServerOptions};
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL};
    use windows::Win32::Security::Authorization::{
        ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows::Win32::Security::{
        GetTokenInformation, TokenUser, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
    };
    use windows::Win32::System::Pipes::GetNamedPipeClientProcessId;
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    fn wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    /// SID string of the user this process runs as (SYSTEM => `S-1-5-18`).
    fn current_user_sid() -> Option<String> {
        unsafe {
            let mut token = HANDLE::default();
            OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
            let mut len = 0u32;
            let _ = GetTokenInformation(token, TokenUser, None, 0, &mut len);
            let mut buf = vec![0u8; len as usize];
            let ok = len > 0
                && GetTokenInformation(token, TokenUser, Some(buf.as_mut_ptr().cast()), len, &mut len)
                    .is_ok();
            let _ = CloseHandle(token);
            if !ok {
                return None;
            }
            let user = &*(buf.as_ptr() as *const TOKEN_USER);
            let mut p = windows::core::PWSTR::null();
            ConvertSidToStringSidW(user.User.Sid, &mut p).ok()?;
            let s = p.to_string().ok();
            let _ = LocalFree(Some(HLOCAL(p.0.cast())));
            s
        }
    }

    /// Create the first server-side pipe instance for `name` with an explicit DACL:
    /// SYSTEM + Administrators + the user this process runs as (needed for `--monitor`).
    /// Remote pipe clients are rejected.
    pub fn create_server(name: &str) -> Result<NamedPipeServer> {
        create_server_with_sid(name, current_user_sid().as_deref())
    }

    /// Create a pipe restricted to SYSTEM, administrators and the intended user.
    /// The caller must derive `sid` from the exact process token used to launch the client.
    pub fn create_server_for_user(name: &str, sid: &str) -> Result<NamedPipeServer> {
        if !sid.starts_with("S-1-") || !sid[4..].bytes().all(|b| b.is_ascii_digit() || b == b'-') {
            return Err(Error::Ipc("invalid user SID".into()));
        }
        create_server_with_sid(name, Some(sid))
    }

    fn create_server_with_sid(name: &str, sid: Option<&str>) -> Result<NamedPipeServer> {
        let mut sddl = String::from("D:P(A;;GA;;;SY)(A;;GA;;;BA)");
        if let Some(sid) = sid {
            sddl.push_str(&format!("(A;;GA;;;{sid})"));
        }
        let w = wide(&sddl);
        unsafe {
            let mut sd = PSECURITY_DESCRIPTOR::default();
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                PCWSTR(w.as_ptr()),
                SDDL_REVISION_1,
                &mut sd,
                None,
            )
            .map_err(|e| Error::Ipc(format!("pipe sddl: {e}")))?;
            let sa = SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: sd.0,
                bInheritHandle: false.into(),
            };
            let res = ServerOptions::new()
                .first_pipe_instance(true)
                .reject_remote_clients(true)
                .create_with_security_attributes_raw(name, &sa as *const _ as *mut c_void);
            let _ = LocalFree(Some(HLOCAL(sd.0)));
            res.map_err(|e| Error::Ipc(format!("pipe create: {e}")))
        }
    }

    /// PID of the process connected to the client end of this pipe instance.
    pub fn client_pid(server: &NamedPipeServer) -> Result<u32> {
        let mut pid = 0u32;
        unsafe {
            GetNamedPipeClientProcessId(HANDLE(server.as_raw_handle()), &mut pid)
                .map_err(|e| Error::Ipc(format!("pipe client pid: {e}")))?;
        }
        Ok(pid)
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
