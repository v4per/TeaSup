//! Session management: WTS enumeration and launching the per-session worker.
//!
//! In Session 0 (Windows service) the worker is started in the interactive user's
//! session with winlogon's duplicated token (SYSTEM, matching the pipe DACL).
//! In `--monitor` mode the worker is a plain child of the same interactive session.

use std::path::Path;
use std::process::Stdio;

use teasup_common::{Error, Result};

/// Interactive (logged-on, active) sessions suitable for a worker, sorted by id.
pub fn active_sessions() -> Vec<u32> {
    #[cfg(windows)]
    {
        use windows::Win32::System::RemoteDesktop::{
            WTSActive, WTSEnumerateSessionsW, WTSFreeMemory, WTS_CURRENT_SERVER_HANDLE, WTS_SESSION_INFOW,
        };
        let mut sessions = Vec::new();
        unsafe {
            let mut info: *mut WTS_SESSION_INFOW = std::ptr::null_mut();
            let mut count = 0u32;
            if WTSEnumerateSessionsW(Some(WTS_CURRENT_SERVER_HANDLE), 0, 1, &mut info, &mut count).is_ok() {
                for s in std::slice::from_raw_parts(info, count as usize) {
                    if s.SessionId != 0 && s.State == WTSActive {
                        sessions.push(s.SessionId);
                    }
                }
                WTSFreeMemory(info.cast());
            }
        }
        sessions.sort_unstable();
        sessions
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// Handle wrapper that is safe to move between threads (process/pipe handle).
struct OwnedHandle(windows::Win32::Foundation::HANDLE);
unsafe impl Send for OwnedHandle {}
impl OwnedHandle {
    fn raw(&self) -> windows::Win32::Foundation::HANDLE {
        self.0
    }
}
impl Drop for OwnedHandle {
    fn drop(&mut self) {
        use windows::Win32::Foundation::{CloseHandle, HANDLE};
        if self.0 != HANDLE::default() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

/// A spawned worker process; killed when dropped.
pub enum Worker {
    Tokio(Box<tokio::process::Child>),
    Win(WinWorker),
}

/// Worker launched into another session with `CreateProcessAsUserW`.
pub struct WinWorker {
    process: OwnedHandle,
    pid: u32,
    stdin: Option<OwnedHandle>,
}

impl Worker {
    pub fn pid(&self) -> u32 {
        match self {
            Worker::Tokio(c) => c.id().unwrap_or(0),
            Worker::Win(w) => w.pid,
        }
    }

    /// Write the one-time pipe token to the worker's stdin and close it.
    pub async fn write_token(&mut self, token: &str) -> Result<()> {
        match self {
            Worker::Tokio(c) => {
                use tokio::io::AsyncWriteExt;
                let stdin = c
                    .stdin
                    .as_mut()
                    .ok_or_else(|| Error::Ipc("worker stdin missing".into()))?;
                stdin
                    .write_all(format!("{token}\n").as_bytes())
                    .await
                    .map_err(|e| Error::Ipc(format!("worker stdin: {e}")))?;
                drop(c.stdin.take());
                Ok(())
            }
            Worker::Win(w) => w.write_token(token),
        }
    }
}

impl WinWorker {
    fn write_token(&mut self, token: &str) -> Result<()> {
        use windows::Win32::Storage::FileSystem::WriteFile;
        let stdin = self
            .stdin
            .take()
            .ok_or_else(|| Error::Ipc("worker stdin missing".into()))?;
        let data = format!("{token}\n");
        let mut written = 0u32;
        unsafe {
            WriteFile(stdin.raw(), Some(data.as_bytes()), Some(&mut written), None)
                .map_err(|e| Error::Ipc(format!("worker stdin: {e}")))?;
        }
        drop(stdin);
        Ok(())
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        match self {
            Worker::Tokio(c) => {
                let _ = c.start_kill();
            }
            Worker::Win(w) => {
                use windows::Win32::System::Threading::TerminateProcess;
                unsafe {
                    let _ = TerminateProcess(w.process.raw(), 1);
                }
            }
        }
    }
}

/// Start `teasup-worker.exe` for `session_id` and connect it to `pipe`.
///
/// `interactive` means the service runs inside the same interactive session
/// (`--monitor`); otherwise the worker is created in `session_id` via winlogon's token.
pub async fn spawn_worker(session_id: u32, pipe: &str, interactive: bool) -> Result<Worker> {
    let exe = std::env::current_exe()
        .map_err(Error::Io)?
        .with_file_name("teasup-worker.exe");
    if interactive {
        let child = tokio::process::Command::new(&exe)
            .args(["--session-id", &session_id.to_string(), "--pipe", pipe])
            .stdin(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| Error::Ipc(format!("worker spawn: {e}")))?;
        return Ok(Worker::Tokio(Box::new(child)));
    }
    Ok(Worker::Win(spawn_in_session(session_id, &exe, pipe)?))
}

#[cfg(any(windows, test))]
fn winlogon_pid(session_id: u32) -> Option<u32> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut pe = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut found = None;
        if Process32FirstW(snap, &mut pe).is_ok() {
            loop {
                let name = String::from_utf16_lossy(&pe.szExeFile);
                if name.trim_end_matches('\0').eq_ignore_ascii_case("winlogon.exe") {
                    let mut sid = 0u32;
                    // Requires PROCESS_QUERY_INFORMATION on winlogon: works from SYSTEM.
                    if ProcessIdToSessionId(pe.th32ProcessID, &mut sid).is_ok() && sid == session_id {
                        found = Some(pe.th32ProcessID);
                        break;
                    }
                }
                if Process32NextW(snap, &mut pe).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
        found
    }
}

fn spawn_in_session(session_id: u32, exe: &Path, pipe: &str) -> Result<WinWorker> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Foundation::{
        CloseHandle, SetHandleInformation, GENERIC_WRITE, HANDLE, HANDLE_FLAG_INHERIT,
    };
    use windows::Win32::Security::{
        DuplicateTokenEx, SecurityImpersonation, TokenPrimary, SECURITY_ATTRIBUTES, TOKEN_ALL_ACCESS,
        TOKEN_ASSIGN_PRIMARY, TOKEN_DUPLICATE, TOKEN_QUERY,
    };
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::Win32::System::Pipes::CreatePipe;
    use windows::Win32::System::Threading::{
        CreateProcessAsUserW, OpenProcess, OpenProcessToken, CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT,
        PROCESS_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION, STARTF_USESTDHANDLES, STARTUPINFOW,
    };

    let pid = winlogon_pid(session_id)
        .ok_or_else(|| Error::Internal(format!("winlogon not found in session {session_id}")))?;
    let exe_w: Vec<u16> = exe.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let mut cmd: Vec<u16> = format!(
        "\"{}\" --session-id {session_id} --pipe \"{pipe}\"",
        exe.display()
    )
    .encode_utf16()
    .chain(std::iter::once(0))
    .collect();
    let nul_w: Vec<u16> = "NUL\0".encode_utf16().collect();
    let inherit = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: std::ptr::null_mut(),
        bInheritHandle: true.into(),
    };

    unsafe {
        let hproc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
            .map_err(|e| Error::Internal(format!("open winlogon: {e}")))?;
        let mut token = HANDLE::default();
        OpenProcessToken(
            hproc,
            TOKEN_DUPLICATE | TOKEN_ASSIGN_PRIMARY | TOKEN_QUERY,
            &mut token,
        )
        .map_err(|e| Error::Internal(format!("winlogon token: {e}")))?;
        let _ = CloseHandle(hproc);
        let mut primary = HANDLE::default();
        DuplicateTokenEx(
            token,
            TOKEN_ALL_ACCESS,
            None,
            SecurityImpersonation,
            TokenPrimary,
            &mut primary,
        )
        .map_err(|e| Error::Internal(format!("duplicate token: {e}")))?;
        let _ = CloseHandle(token);
        let primary = OwnedHandle(primary);

        let mut read = HANDLE::default();
        let mut write = HANDLE::default();
        CreatePipe(&mut read, &mut write, Some(&inherit), 0)
            .map_err(|e| Error::Internal(format!("stdin pipe: {e}")))?;
        let read = OwnedHandle(read);
        let write = OwnedHandle(write);
        // The child must inherit only the read end; keep the write end private to the service.
        SetHandleInformation(
            write.raw(),
            HANDLE_FLAG_INHERIT.0,
            windows::Win32::Foundation::HANDLE_FLAGS(0),
        )
        .map_err(|e| Error::Internal(format!("stdin inherit: {e}")))?;

        let nul = CreateFileW(
            PCWSTR(nul_w.as_ptr()),
            GENERIC_WRITE.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            Some(&inherit as *const SECURITY_ATTRIBUTES),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
        .map_err(|e| Error::Internal(format!("nul device: {e}")))?;
        let nul = OwnedHandle(nul);

        let si = STARTUPINFOW {
            cb: std::mem::size_of::<STARTUPINFOW>() as u32,
            dwFlags: STARTF_USESTDHANDLES,
            hStdInput: read.raw(),
            hStdOutput: nul.raw(),
            hStdError: nul.raw(),
            ..Default::default()
        };
        let mut pi = PROCESS_INFORMATION::default();
        CreateProcessAsUserW(
            Some(primary.raw()),
            PCWSTR(exe_w.as_ptr()),
            Some(PWSTR(cmd.as_mut_ptr())),
            None,
            None,
            true,
            CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT,
            None,
            PCWSTR::null(),
            &si,
            &mut pi,
        )
        .map_err(|e| Error::Internal(format!("create worker in session {session_id}: {e}")))?;
        let _ = CloseHandle(pi.hThread);
        drop(read);
        drop(nul);
        Ok(WinWorker {
            process: OwnedHandle(pi.hProcess),
            pid: pi.dwProcessId,
            stdin: Some(write),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs SYSTEM: ProcessIdToSessionId(winlogon) is access denied for a normal user"]
    fn winlogon_pid_is_session_scoped() {
        // Run elevated: current session has winlogon.exe; session 0 has none.
        let mut sid = 0u32;
        unsafe { windows::Win32::System::RemoteDesktop::ProcessIdToSessionId(std::process::id(), &mut sid) }
            .unwrap();
        if sid != 0 {
            assert!(winlogon_pid(sid).is_some());
            assert!(winlogon_pid(0).is_none());
        }
    }
}
