//! Host-level terminal: interactive ConPTY shells and one-shot `exec` scripts.
//! Runs in the service process (SYSTEM when installed) with a sanitized
//! environment; only privileged masters may call it (audited to `audit.log`).

use std::collections::{HashMap, VecDeque};
use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex as StdMutex, OnceLock};
use std::time::{Duration, Instant};

use prost::Message;
use teasup_common::{limits::CONTROL_MAX, Error, Result};
use teasup_protocol::{
    action, Envelope, TerminalData, TerminalExec, TerminalExecResult, TerminalFrame, TerminalOpen,
    TerminalResize,
};

use crate::audit::hash_script;
use crate::Host;

const MAX_WRITE: usize = 64 * 1024;
const MAX_SCRIPT: usize = 64 * 1024;
/// Per-stream stdout/stderr cap for `exec`; two streams stay well under CONTROL_MAX.
const MAX_OUT: usize = 64 * 1024;
const DEFAULT_TIMEOUT_SEC: u32 = 60;
const DEFAULT_COLS: u32 = 120;
const DEFAULT_ROWS: u32 = 30;
/// Scrollback kept for a detached session so a reattach can replay the screen.
const MAX_SCROLLBACK: usize = 256 * 1024;
/// How long a detached shell survives without a master before it is killed.
const DETACH_TTL: Duration = Duration::from_secs(600);
const MAX_SESSIONS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shell {
    PowerShell,
    Cmd,
}

impl Shell {
    fn parse(name: &str) -> Result<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "" | "powershell" | "pwsh" => Ok(Self::PowerShell),
            "cmd" => Ok(Self::Cmd),
            other => Err(Error::InvalidInput(format!("unknown shell: {other}"))),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::PowerShell => "powershell",
            Self::Cmd => "cmd",
        }
    }
}

fn reply(env: &Envelope, code: i32, msg: &str, body: Vec<u8>) -> Envelope {
    let mut resp = teasup_protocol::response(&env.request_id, code, msg, body);
    resp.module = env.module.clone();
    resp.action = env.action.clone();
    resp
}

/// Route one `terminal.*` request. Only privileged masters pass.
pub async fn dispatch(
    conn: &quinn::Connection,
    env: &Envelope,
    payload: &[u8],
    master: &str,
    host: &Host,
) -> Envelope {
    if !host.auth.is_privileged(master) {
        host.audit
            .record(master, &format!("terminal.{}", env.action), "denied");
        return reply(env, -1, "forbidden: privileged master required", vec![]);
    }
    let result: Result<Vec<u8>> = match env.action.as_str() {
        action::OPEN => open(conn, payload, master, host).await,
        action::ATTACH => attach(conn, &env.meta, master, host).await,
        action::WRITE => write(payload, &env.meta).await,
        action::RESIZE => resize(payload, &env.meta),
        action::CLOSE => close(&env.meta, master, host),
        action::EXEC => exec(payload, master, host).await,
        _ => return reply(env, -1, "unsupported terminal action", vec![]),
    };
    match result {
        Ok(body) => reply(env, 0, "ok", body),
        Err(e) => reply(env, -1, &e.to_string(), vec![]),
    }
}

fn session_id(meta: &HashMap<String, String>) -> Result<String> {
    meta.get("id")
        .filter(|s| !s.is_empty())
        .cloned()
        .ok_or_else(|| Error::InvalidInput("missing session id".into()))
}

/// Shared state of one shell. The reader keeps pumping output while no master is
/// attached, so a dropped connection can reattach and replay the scrollback.
struct Live {
    session: Arc<Session>,
    scrollback: VecDeque<u8>,
    subscriber: Option<(u64, tokio::sync::mpsc::Sender<Output>)>,
    generation: u64,
    exit: Option<i32>,
    /// When the last master detached; `None` while someone is attached.
    detached: Option<Instant>,
}

enum Output {
    Data(Vec<u8>),
    Done(i32),
}

async fn open(conn: &quinn::Connection, payload: &[u8], master: &str, host: &Host) -> Result<Vec<u8>> {
    let req =
        TerminalOpen::decode(payload).map_err(|e| Error::InvalidInput(format!("terminal.open: {e}")))?;
    let shell = Shell::parse(&req.shell)?;
    let cols = if req.cols == 0 { DEFAULT_COLS } else { req.cols };
    let rows = if req.rows == 0 { DEFAULT_ROWS } else { req.rows };
    validate_size(cols, rows)?;

    let id = uuid::Uuid::new_v4().to_string();
    let pty = spawn_conpty(shell, cols, rows)?;
    let live = Arc::new(StdMutex::new(Live {
        session: Arc::new(pty.session),
        scrollback: VecDeque::new(),
        subscriber: None,
        generation: 0,
        exit: None,
        detached: Some(Instant::now()),
    }));
    {
        let mut map = sessions().lock().unwrap();
        if map.len() >= MAX_SESSIONS {
            return Err(Error::InvalidInput("too many terminal sessions".into()));
        }
        map.insert(id.clone(), live.clone());
    }
    spawn_reader(live.clone(), pty.output, id.clone());
    if let Err(e) = connect_stream(conn, live, &id).await {
        terminate(&id);
        return Err(e);
    }
    host.audit.record(
        master,
        "terminal.open",
        &format!("shell={} cols={cols} rows={rows} session={id}", shell.as_str()),
    );
    Ok(id.into_bytes())
}

async fn attach(
    conn: &quinn::Connection,
    meta: &HashMap<String, String>,
    master: &str,
    host: &Host,
) -> Result<Vec<u8>> {
    let id = session_id(meta)?;
    let live = get_live(&id)?;
    connect_stream(conn, live, &id).await?;
    host.audit
        .record(master, "terminal.attach", &format!("session={id}"));
    Ok(id.into_bytes())
}

/// Point the shell's output at `conn`, replaying the scrollback first.
async fn connect_stream(conn: &quinn::Connection, live: Arc<StdMutex<Live>>, id: &str) -> Result<()> {
    let send = conn
        .open_uni()
        .await
        .map_err(|e| Error::Transport(format!("open_uni: {e}")))?;
    let (generation, scrollback, done, rx) = {
        let mut l = live.lock().unwrap();
        let scrollback: Vec<u8> = l.scrollback.iter().copied().collect();
        match l.exit {
            Some(code) => (0, scrollback, Some(code), None),
            None => {
                l.generation += 1;
                let generation = l.generation;
                let (tx, rx) = tokio::sync::mpsc::channel(64);
                l.subscriber = Some((generation, tx));
                l.detached = None;
                (generation, scrollback, None, Some(rx))
            }
        }
    };
    let attach = Attach {
        generation,
        scrollback,
        done,
        rx,
    };
    let id = id.to_string();
    let conn = conn.clone();
    tokio::spawn(async move {
        forward(conn, send, live, attach, id).await;
    });
    Ok(())
}

/// One attachment's handoff from `connect_stream` to `forward`.
struct Attach {
    generation: u64,
    scrollback: Vec<u8>,
    done: Option<i32>,
    rx: Option<tokio::sync::mpsc::Receiver<Output>>,
}

/// Write one attachment's frames until the shell ends (with `done`), the master
/// goes away, or a newer attachment replaces this one.
async fn forward(
    conn: quinn::Connection,
    mut send: quinn::SendStream,
    live: Arc<StdMutex<Live>>,
    attach: Attach,
    id: String,
) {
    let Attach {
        generation,
        scrollback,
        done,
        mut rx,
    } = attach;
    let mut ended = false;
    let mut ok = true;
    for chunk in scrollback.chunks(16 * 1024) {
        let frame = TerminalFrame {
            data: chunk.to_vec(),
            done: false,
            exit_code: 0,
        };
        if write_terminal_frame(&mut send, frame).await.is_err() {
            ok = false;
            break;
        }
    }
    if ok {
        if let Some(code) = done {
            let frame = TerminalFrame {
                data: Vec::new(),
                done: true,
                exit_code: code,
            };
            ended = write_terminal_frame(&mut send, frame).await.is_ok();
        } else if let Some(rx) = rx.as_mut() {
            loop {
                // A silent connection drop never fails a write: watch it directly.
                let msg = tokio::select! {
                    msg = rx.recv() => msg,
                    _ = conn.closed() => None,
                };
                let Some(msg) = msg else { break };
                let (frame, last) = match msg {
                    Output::Data(data) => (
                        TerminalFrame {
                            data,
                            done: false,
                            exit_code: 0,
                        },
                        false,
                    ),
                    Output::Done(code) => (
                        TerminalFrame {
                            data: Vec::new(),
                            done: true,
                            exit_code: code,
                        },
                        true,
                    ),
                };
                if write_terminal_frame(&mut send, frame).await.is_err() {
                    break;
                }
                if last {
                    ended = true;
                    break;
                }
            }
        }
    }
    let mut detach = false;
    {
        let mut l = live.lock().unwrap();
        if l.subscriber.as_ref().is_some_and(|(g, _)| *g == generation) {
            l.subscriber = None;
            if !ended {
                l.detached = Some(Instant::now());
                detach = true;
            }
        }
    }
    if detach {
        spawn_expiry(id, live);
        return;
    }
    let _ = send.finish();
    if ended {
        let _ = send.stopped().await;
        // Exit code delivered: the shell must not be reattached.
        terminate(&id);
    }
}

async fn write_terminal_frame(send: &mut quinn::SendStream, frame: TerminalFrame) -> Result<()> {
    teasup_transport::framing::write_frame(send, &frame.encode_to_vec(), CONTROL_MAX)
        .await
        .map_err(|e| Error::Transport(format!("terminal frame: {e}")))
}

/// Read the shell's output into the scrollback and the current subscriber.
fn spawn_reader(live: Arc<StdMutex<Live>>, output: OwnedHandle, id: String) {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<Vec<u8>>(32);
    let reader = tokio::task::spawn_blocking(move || {
        let mut buf = [0u8; 16 * 1024];
        loop {
            match read_pipe(output.raw(), &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if tx.blocking_send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
            }
        }
    });
    tokio::spawn(async move {
        while let Some(chunk) = rx.recv().await {
            let mut overflowed = false;
            {
                let mut l = live.lock().unwrap();
                l.scrollback.extend(chunk.iter());
                while l.scrollback.len() > MAX_SCROLLBACK {
                    l.scrollback.pop_front();
                }
                if let Some((_, tx)) = &l.subscriber {
                    if tx.try_send(Output::Data(chunk)).is_err() {
                        // A stalled master must not block the shell: detach it.
                        l.subscriber = None;
                        l.detached = Some(Instant::now());
                        overflowed = true;
                    }
                }
            }
            if overflowed {
                spawn_expiry(id.clone(), live.clone());
            }
        }
        let _ = reader.await;
        let session = live.lock().unwrap().session.clone();
        let (code, _) = tokio::task::spawn_blocking(move || wait_exit_code(&session.process, u32::MAX))
            .await
            .unwrap_or((-1, false));
        let mut l = live.lock().unwrap();
        l.exit = Some(code);
        if let Some((_, tx)) = &l.subscriber {
            if tx.try_send(Output::Done(code)).is_err() {
                l.subscriber = None;
            }
        }
    });
}

/// Kill a detached shell after `DETACH_TTL` so orphaned SYSTEM shells cannot pile up.
fn spawn_expiry(id: String, live: Arc<StdMutex<Live>>) {
    tokio::spawn(async move {
        tokio::time::sleep(DETACH_TTL).await;
        let expired = {
            let l = live.lock().unwrap();
            l.detached.is_some_and(|t| t.elapsed() >= DETACH_TTL)
        };
        if expired {
            terminate(&id);
        }
    });
}

/// Kill the shell (if any) and forget the session.
fn terminate(id: &str) -> bool {
    let live = sessions().lock().unwrap().remove(id);
    match live {
        Some(live) => {
            live.lock().unwrap().session.kill();
            true
        }
        None => false,
    }
}

async fn write(payload: &[u8], meta: &HashMap<String, String>) -> Result<Vec<u8>> {
    let id = session_id(meta)?;
    let req =
        TerminalData::decode(payload).map_err(|e| Error::InvalidInput(format!("terminal.write: {e}")))?;
    if req.data.is_empty() || req.data.len() > MAX_WRITE {
        return Err(Error::InvalidInput("terminal.write: bad data size".into()));
    }
    let session = get_session(&id)?;
    tokio::task::spawn_blocking(move || session.write(&req.data))
        .await
        .map_err(|e| Error::Internal(format!("write task: {e}")))??;
    Ok(Vec::new())
}

fn resize(payload: &[u8], meta: &HashMap<String, String>) -> Result<Vec<u8>> {
    let id = session_id(meta)?;
    let req =
        TerminalResize::decode(payload).map_err(|e| Error::InvalidInput(format!("terminal.resize: {e}")))?;
    validate_size(req.cols, req.rows)?;
    let session = get_session(&id)?;
    session.resize(req.cols, req.rows)?;
    Ok(Vec::new())
}

fn close(meta: &HashMap<String, String>, master: &str, host: &Host) -> Result<Vec<u8>> {
    let id = session_id(meta)?;
    if !terminate(&id) {
        return Err(Error::InvalidInput("unknown terminal session".into()));
    }
    host.audit
        .record(master, "terminal.close", &format!("session={id}"));
    Ok(Vec::new())
}

async fn exec(payload: &[u8], master: &str, host: &Host) -> Result<Vec<u8>> {
    let req =
        TerminalExec::decode(payload).map_err(|e| Error::InvalidInput(format!("terminal.exec: {e}")))?;
    let shell = Shell::parse(&req.shell)?;
    if req.script.is_empty() || req.script.len() > MAX_SCRIPT {
        return Err(Error::InvalidInput("terminal.exec: bad script size".into()));
    }
    let timeout_sec = if req.timeout_sec == 0 {
        DEFAULT_TIMEOUT_SEC
    } else {
        req.timeout_sec.clamp(1, 600)
    };
    let script = req.script;
    let hash = hash_script(&script);
    let started = std::time::Instant::now();
    let result = tokio::task::spawn_blocking(move || run_exec(shell, &script, timeout_sec))
        .await
        .map_err(|e| Error::Internal(format!("exec task: {e}")))??;
    host.audit.record(
        master,
        "terminal.exec",
        &format!(
            "shell={} hash={hash} exit={} timed_out={} ms={}",
            shell.as_str(),
            result.exit_code,
            result.timed_out,
            started.elapsed().as_millis()
        ),
    );
    Ok(result.encode_to_vec())
}

fn get_session(id: &str) -> Result<Arc<Session>> {
    let live = get_live(id)?;
    let session = live.lock().unwrap().session.clone();
    Ok(session)
}

fn get_live(id: &str) -> Result<Arc<StdMutex<Live>>> {
    sessions()
        .lock()
        .unwrap()
        .get(id)
        .cloned()
        .ok_or_else(|| Error::InvalidInput("unknown terminal session".into()))
}

fn validate_size(cols: u32, rows: u32) -> Result<()> {
    if !(20..=400).contains(&cols) || !(5..=200).contains(&rows) {
        return Err(Error::InvalidInput("terminal size out of range".into()));
    }
    Ok(())
}

fn sessions() -> &'static StdMutex<HashMap<String, Arc<StdMutex<Live>>>> {
    static SESSIONS: OnceLock<StdMutex<HashMap<String, Arc<StdMutex<Live>>>>> = OnceLock::new();
    SESSIONS.get_or_init(|| StdMutex::new(HashMap::new()))
}

fn system_root() -> String {
    std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())
}

/// Explicit environment block (UTF-16, double NUL): no user variables leak in.
fn env_block() -> Vec<u16> {
    let root = system_root();
    let vars = [
        ("SystemRoot", root.clone()),
        ("windir", root.clone()),
        ("ComSpec", format!(r"{root}\System32\cmd.exe")),
        ("PATHEXT", ".COM;.EXE;.BAT;.CMD".into()),
        ("PATH", format!(r"{root}\System32;{root};{root}\System32\Wbem")),
        ("TEMP", format!(r"{root}\Temp")),
        ("TMP", format!(r"{root}\Temp")),
    ];
    let mut block = Vec::new();
    for (k, v) in vars {
        block.extend(format!("{k}={v}").encode_utf16());
        block.push(0);
    }
    block.push(0);
    block
}

fn win(e: windows::core::Error) -> Error {
    Error::Internal(format!("win32: {e}"))
}

// ---- Win32 ownership helpers -------------------------------------------------

struct OwnedHandle(windows::Win32::Foundation::HANDLE);
unsafe impl Send for OwnedHandle {}
unsafe impl Sync for OwnedHandle {}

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

struct Session {
    conpty: isize,
    input: OwnedHandle,
    process: Arc<OwnedHandle>,
}
unsafe impl Send for Session {}
unsafe impl Sync for Session {}

impl Session {
    fn write(&self, data: &[u8]) -> Result<()> {
        use windows::Win32::Storage::FileSystem::WriteFile;
        let mut written = 0u32;
        unsafe { WriteFile(self.input.raw(), Some(data), Some(&mut written), None) }.map_err(win)?;
        if written as usize != data.len() {
            return Err(Error::Internal("short write to terminal".into()));
        }
        Ok(())
    }

    fn resize(&self, cols: u32, rows: u32) -> Result<()> {
        use windows::Win32::System::Console::{ResizePseudoConsole, COORD, HPCON};
        let size = COORD {
            X: cols as i16,
            Y: rows as i16,
        };
        unsafe { ResizePseudoConsole(HPCON(self.conpty), size) }.map_err(win)
    }

    /// Terminate the shell; closing the pseudoconsole in `Drop` then ends its
    /// output pipe so the reader exits.
    fn kill(&self) {
        use windows::Win32::System::Threading::TerminateProcess;
        unsafe {
            let _ = TerminateProcess(self.process.raw(), 1);
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        use windows::Win32::System::Console::{ClosePseudoConsole, HPCON};
        use windows::Win32::System::Threading::TerminateProcess;
        unsafe {
            let _ = TerminateProcess(self.process.raw(), 1);
            ClosePseudoConsole(HPCON(self.conpty));
        }
    }
}

fn make_pipe(inherit: bool) -> Result<(OwnedHandle, OwnedHandle)> {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Security::SECURITY_ATTRIBUTES;
    use windows::Win32::System::Pipes::CreatePipe;
    let sa = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: std::ptr::null_mut(),
        bInheritHandle: inherit.into(),
    };
    let mut read = HANDLE::default();
    let mut write = HANDLE::default();
    unsafe { CreatePipe(&mut read, &mut write, Some(&sa), 0) }.map_err(win)?;
    Ok((OwnedHandle(read), OwnedHandle(write)))
}

fn read_pipe(handle: windows::Win32::Foundation::HANDLE, buf: &mut [u8]) -> std::io::Result<usize> {
    use windows::Win32::Storage::FileSystem::ReadFile;
    let mut read = 0u32;
    unsafe { ReadFile(handle, Some(buf), Some(&mut read), None) }
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(read as usize)
}

/// Wait for process exit (u32::MAX ms = infinite) and return `(exit_code, timed_out)`.
fn wait_exit_code(process: &OwnedHandle, timeout_ms: u32) -> (i32, bool) {
    use windows::Win32::Foundation::WAIT_TIMEOUT;
    use windows::Win32::System::Threading::{GetExitCodeProcess, TerminateProcess, WaitForSingleObject};
    let h = process.raw();
    let mut timed_out = false;
    let wait = unsafe { WaitForSingleObject(h, timeout_ms) };
    if wait == WAIT_TIMEOUT {
        timed_out = true;
        unsafe {
            let _ = TerminateProcess(h, 1);
            WaitForSingleObject(h, u32::MAX);
        }
    }
    let mut code = 0u32;
    unsafe { GetExitCodeProcess(h, &mut code) }.map_err(win).ok();
    (code as i32, timed_out)
}

// ---- ConPTY interactive shell ------------------------------------------------

struct PseudoSession {
    session: Session,
    output: OwnedHandle,
}

fn spawn_conpty(shell: Shell, cols: u32, rows: u32) -> Result<PseudoSession> {
    use windows::Win32::System::Console::{ClosePseudoConsole, CreatePseudoConsole, COORD, HPCON};
    use windows::Win32::System::Threading::{
        DeleteProcThreadAttributeList, InitializeProcThreadAttributeList,
    };

    let (in_read, in_write) = make_pipe(true)?;
    let (out_read, out_write) = make_pipe(true)?;
    let size = COORD {
        X: cols as i16,
        Y: rows as i16,
    };
    let conpty = unsafe { CreatePseudoConsole(size, in_read.raw(), out_write.raw(), 0) }.map_err(win)?;
    let raw = conpty.0;

    let built = (|| -> Result<OwnedHandle> {
        let mut attr_size = 0usize;
        let _ = unsafe { InitializeProcThreadAttributeList(None, 1, None, &mut attr_size) };
        if attr_size == 0 {
            return Err(Error::Internal("attribute list size".into()));
        }
        let mut attr_buf = vec![0u8; attr_size];
        let list =
            windows::Win32::System::Threading::LPPROC_THREAD_ATTRIBUTE_LIST(attr_buf.as_mut_ptr().cast());
        unsafe { InitializeProcThreadAttributeList(Some(list), 1, None, &mut attr_size) }.map_err(win)?;
        let updated = unsafe {
            windows::Win32::System::Threading::UpdateProcThreadAttribute(
                list,
                0,
                windows::Win32::System::Threading::PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize,
                // The attribute wants the HPCON value itself, not a pointer to it
                // (see Microsoft's EchoCon sample).
                Some(raw as *const c_void),
                std::mem::size_of::<isize>(),
                None,
                None,
            )
        };
        let result = updated.map_err(win).and_then(|()| create_shell(shell, list));
        unsafe { DeleteProcThreadAttributeList(list) };
        result
    })();

    // The pseudoconsole owns its ends now; close ours so output EOFs when it exits.
    drop(in_read);
    drop(out_write);
    let process = match built {
        Ok(p) => p,
        Err(e) => {
            unsafe { ClosePseudoConsole(HPCON(raw)) };
            return Err(e);
        }
    };
    Ok(PseudoSession {
        session: Session {
            conpty: raw,
            input: in_write,
            process: Arc::new(process),
        },
        output: out_read,
    })
}

fn create_shell(
    shell: Shell,
    attr_list: windows::Win32::System::Threading::LPPROC_THREAD_ATTRIBUTE_LIST,
) -> Result<OwnedHandle> {
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        CreateProcessW, CREATE_UNICODE_ENVIRONMENT, EXTENDED_STARTUPINFO_PRESENT, PROCESS_INFORMATION,
        STARTF_USESTDHANDLES, STARTUPINFOEXW,
    };
    let root = system_root();
    let (exe, args) = match shell {
        Shell::PowerShell => (
            format!(r"{root}\System32\WindowsPowerShell\v1.0\powershell.exe"),
            "-NoLogo",
        ),
        Shell::Cmd => (format!(r"{root}\System32\cmd.exe"), ""),
    };
    let exe_w: Vec<u16> = exe.encode_utf16().chain(std::iter::once(0)).collect();
    let line = if args.is_empty() {
        format!("\"{exe}\"")
    } else {
        format!("\"{exe}\" {args}")
    };
    let mut cmd_w: Vec<u16> = line.encode_utf16().chain(std::iter::once(0)).collect();
    let cwd_w: Vec<u16> = format!(r"{root}\System32")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let env = env_block();
    let mut si = STARTUPINFOEXW {
        lpAttributeList: attr_list,
        ..Default::default()
    };
    si.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
    // Null std handles + STARTF_USESTDHANDLES: otherwise CreateProcessW copies the
    // service's own (redirected) std handles and the shell never writes to the PTY.
    si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    let mut pi = PROCESS_INFORMATION::default();
    unsafe {
        CreateProcessW(
            PCWSTR(exe_w.as_ptr()),
            Some(PWSTR(cmd_w.as_mut_ptr())),
            None,
            None,
            false,
            EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT,
            Some(env.as_ptr() as *const c_void),
            PCWSTR(cwd_w.as_ptr()),
            &si.StartupInfo,
            &mut pi,
        )
    }
    .map_err(win)?;
    unsafe {
        let _ = CloseHandle(pi.hThread);
    }
    Ok(OwnedHandle(pi.hProcess))
}

// ---- One-shot exec -----------------------------------------------------------

fn run_exec(shell: Shell, script: &str, timeout_sec: u32) -> Result<TerminalExecResult> {
    let dir: PathBuf = std::env::temp_dir().join(format!("teasup-exec-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).map_err(Error::Io)?;
    let ext = match shell {
        Shell::PowerShell => "ps1",
        Shell::Cmd => "cmd",
    };
    let script_path = dir.join(format!("script.{ext}"));
    let mut content = Vec::new();
    if shell == Shell::PowerShell {
        content.extend_from_slice(&[0xEF, 0xBB, 0xBF]); // Windows PowerShell 5.1 needs the BOM for UTF-8
    }
    content.extend_from_slice(script.as_bytes());
    std::fs::write(&script_path, content).map_err(Error::Io)?;
    let result = spawn_and_capture(shell, &script_path, &dir, timeout_sec);
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn spawn_and_capture(
    shell: Shell,
    script_path: &std::path::Path,
    dir: &std::path::Path,
    timeout_sec: u32,
) -> Result<TerminalExecResult> {
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE};
    use windows::Win32::Security::SECURITY_ATTRIBUTES;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::Win32::System::Threading::{
        CreateProcessW, CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, PROCESS_INFORMATION,
        STARTF_USESTDHANDLES, STARTUPINFOW,
    };

    let inherit = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: std::ptr::null_mut(),
        bInheritHandle: true.into(),
    };
    // Inheritable file handles instead of pipes: grandchildren cannot hold them
    // open and block the reader, and output up to MAX_OUT never deadlocks.
    let out_path = dir.join("stdout.bin");
    let err_path = dir.join("stderr.bin");
    let open_out = |path: &std::path::Path| -> Result<OwnedHandle> {
        let w: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let h = unsafe {
            CreateFileW(
                PCWSTR(w.as_ptr()),
                GENERIC_WRITE.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                Some(&inherit),
                CREATE_ALWAYS,
                FILE_ATTRIBUTE_NORMAL,
                None,
            )
        }
        .map_err(win)?;
        Ok(OwnedHandle(h))
    };
    let out_w = open_out(&out_path)?;
    let err_w = open_out(&err_path)?;
    let nul_w: Vec<u16> = "NUL\0".encode_utf16().collect();
    let nul = OwnedHandle(
        unsafe {
            CreateFileW(
                PCWSTR(nul_w.as_ptr()),
                GENERIC_READ.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                Some(&inherit),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                None,
            )
        }
        .map_err(win)?,
    );

    let root = system_root();
    let (exe, args) = match shell {
        Shell::PowerShell => (
            format!(r"{root}\System32\WindowsPowerShell\v1.0\powershell.exe"),
            format!(
                "-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File \"{}\"",
                script_path.display()
            ),
        ),
        Shell::Cmd => (
            format!(r"{root}\System32\cmd.exe"),
            format!("/D /Q /C \"{}\"", script_path.display()),
        ),
    };
    let exe_w: Vec<u16> = exe.encode_utf16().chain(std::iter::once(0)).collect();
    let mut cmd_w: Vec<u16> = format!("\"{exe}\" {args}")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let cwd_w: Vec<u16> = format!(r"{root}\System32")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let env = env_block();
    let si = STARTUPINFOW {
        cb: std::mem::size_of::<STARTUPINFOW>() as u32,
        dwFlags: STARTF_USESTDHANDLES,
        hStdInput: nul.raw(),
        hStdOutput: out_w.raw(),
        hStdError: err_w.raw(),
        ..Default::default()
    };
    let mut pi = PROCESS_INFORMATION::default();
    let created = unsafe {
        CreateProcessW(
            PCWSTR(exe_w.as_ptr()),
            Some(PWSTR(cmd_w.as_mut_ptr())),
            None,
            None,
            true,
            CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT,
            Some(env.as_ptr() as *const c_void),
            PCWSTR(cwd_w.as_ptr()),
            &si,
            &mut pi,
        )
    }
    .map_err(win);
    // Drop our copies of the child's handles so nothing leaks into later children.
    drop(nul);
    drop(out_w);
    drop(err_w);
    created?;
    unsafe {
        let _ = CloseHandle(pi.hThread);
    }
    let process = OwnedHandle(pi.hProcess);

    let (code, timed_out) = wait_exit_code(&process, timeout_sec.saturating_mul(1000));
    let (stdout, out_truncated) = read_capped(&out_path)?;
    let (stderr, err_truncated) = read_capped(&err_path)?;
    Ok(TerminalExecResult {
        exit_code: code,
        stdout,
        stderr,
        timed_out,
        truncated: out_truncated || err_truncated,
    })
}

fn read_capped(path: &std::path::Path) -> Result<(Vec<u8>, bool)> {
    let bytes = std::fs::read(path).map_err(Error::Io)?;
    if bytes.len() > MAX_OUT {
        Ok((bytes[..MAX_OUT].to_vec(), true))
    } else {
        Ok((bytes, false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_and_size_validation() {
        assert_eq!(Shell::parse("").unwrap(), Shell::PowerShell);
        assert_eq!(Shell::parse("CMD").unwrap(), Shell::Cmd);
        assert!(Shell::parse("bash").is_err());
        assert!(validate_size(120, 30).is_ok());
        assert!(validate_size(19, 30).is_err());
        assert!(validate_size(120, 4).is_err());
        assert!(validate_size(500, 30).is_err());
    }

    #[test]
    fn exec_captures_stdout_stderr_and_exit_code() {
        let result = run_exec(
            Shell::Cmd,
            "echo out-line\r\necho err-line 1>&2\r\nexit /b 7\r\n",
            10,
        )
        .unwrap();
        let stdout = String::from_utf8_lossy(&result.stdout);
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(stdout.contains("out-line"), "stdout: {stdout}");
        assert!(stderr.contains("err-line"), "stderr: {stderr}");
        assert_eq!(result.exit_code, 7);
        assert!(!result.timed_out);
        assert!(!result.truncated);
    }

    #[test]
    fn exec_powershell_script_and_truncation() {
        let result = run_exec(
            Shell::PowerShell,
            "Write-Output ('x' * 70000); Write-Output 'done-ps'",
            120,
        )
        .unwrap();
        assert!(
            !result.timed_out,
            "stderr: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(result.truncated);
        assert_eq!(result.stdout.len(), MAX_OUT);
        assert_eq!(result.exit_code, 0);
    }

    #[test]
    fn exec_times_out() {
        let result = run_exec(Shell::Cmd, "ping -n 30 127.0.0.1 >NUL\r\n", 1).unwrap();
        assert!(result.timed_out);
    }

    #[test]
    fn conpty_shell_roundtrip() {
        for (shell, line) in [
            (Shell::Cmd, &b"echo teasup-pty-marker\r\n"[..]),
            (Shell::PowerShell, &b"Write-Output teasup-pty-marker\r\n"[..]),
        ] {
            let seen = pty_marker(shell, line);
            assert!(
                String::from_utf8_lossy(&seen).contains("teasup-pty-marker"),
                "{shell:?}: got {} bytes",
                seen.len()
            );
        }
    }

    /// Spawn a shell in ConPTY, type `line`, and collect output until the marker shows up.
    fn pty_marker(shell: Shell, line: &[u8]) -> Vec<u8> {
        let PseudoSession { session, output } = spawn_conpty(shell, 80, 24).unwrap();
        session.write(line).unwrap();
        let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            loop {
                match read_pipe(output.raw(), &mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if tx.send(buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        let mut seen = Vec::new();
        while let Ok(chunk) = rx.recv_timeout(std::time::Duration::from_secs(10)) {
            seen.extend_from_slice(&chunk);
            if String::from_utf8_lossy(&seen).contains("teasup-pty-marker") {
                break;
            }
        }
        session.resize(100, 40).unwrap();
        seen
    }
}
