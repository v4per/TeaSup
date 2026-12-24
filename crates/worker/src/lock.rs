//! Session input lock: low-level keyboard/mouse hooks in a dedicated thread
//! with a message loop. Physical input is swallowed, injected input passes;
//! `OPAQUE` also shows a topmost black overlay over the primary monitor.
//! Secure desktop (UAC, Ctrl+Alt+Del) is not covered without a driver.

use std::sync::{mpsc, Mutex, OnceLock};
use std::time::Duration;
use teasup_common::{Error, Result};
pub use teasup_protocol::LockMode;

struct Active {
    mode: LockMode,
    tid: u32,
    thread: std::thread::JoinHandle<()>,
}

fn slot() -> &'static Mutex<Option<Active>> {
    static SLOT: OnceLock<Mutex<Option<Active>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

pub fn lock(mode: LockMode) -> Result<()> {
    let mut slot = slot().lock().unwrap();
    if let Some(active) = slot.take() {
        stop(active);
    }
    *slot = Some(start(mode)?);
    Ok(())
}

pub fn unlock() {
    if let Some(active) = slot().lock().unwrap().take() {
        stop(active);
    }
}

pub fn state_text() -> String {
    match slot().lock().unwrap().as_ref() {
        Some(a) => format!("locked:{}", a.mode.as_str()),
        None => "unlocked".into(),
    }
}

fn stop(active: Active) {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::Foundation::{LPARAM, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};
        let _ = PostThreadMessageW(active.tid, WM_QUIT, WPARAM(0), LPARAM(0));
    }
    let _ = active.thread.join();
}

fn start(mode: LockMode) -> Result<Active> {
    #[cfg(windows)]
    {
        let (tx, rx) = mpsc::channel::<std::result::Result<u32, String>>();
        let thread = std::thread::Builder::new()
            .name("teasup-input-lock".into())
            .spawn(move || {
                if let Err(e) = run(mode, &tx) {
                    let _ = tx.send(Err(e));
                }
            })
            .map_err(|e| Error::Internal(format!("lock thread: {e}")))?;
        match rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(tid)) => Ok(Active { mode, tid, thread }),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(Error::Internal(e))
            }
            Err(_) => Err(Error::Internal("input lock thread did not start".into())),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = mode;
        Err(Error::Internal("input lock requires Windows".into()))
    }
}

#[cfg(windows)]
fn run(
    mode: LockMode,
    ready: &mpsc::Sender<std::result::Result<u32, String>>,
) -> std::result::Result<(), String> {
    use windows::core::w;
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::Graphics::Gdi::{GetStockObject, BLACK_BRUSH, HBRUSH};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
        GetSystemMetrics, RegisterClassW, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx,
        UnregisterClassW, KBDLLHOOKSTRUCT, LLKHF_INJECTED, LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT, SM_CXSCREEN,
        SM_CYSCREEN, WH_KEYBOARD_LL, WH_MOUSE_LL, WNDCLASSW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
        WS_VISIBLE,
    };

    unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        DefWindowProcW(hwnd, msg, w, l)
    }
    unsafe extern "system" fn keyboard_hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
        if code >= 0 {
            let kb = &*(l.0 as *const KBDLLHOOKSTRUCT);
            if !kb.flags.contains(LLKHF_INJECTED) {
                return LRESULT(1);
            }
        }
        CallNextHookEx(None, code, w, l)
    }
    unsafe extern "system" fn mouse_hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
        if code >= 0 {
            let ms = &*(l.0 as *const MSLLHOOKSTRUCT);
            if ms.flags & LLMHF_INJECTED == 0 {
                return LRESULT(1);
            }
        }
        CallNextHookEx(None, code, w, l)
    }

    unsafe {
        let module = GetModuleHandleW(None).map_err(|e| format!("module: {e}"))?;
        let instance = HINSTANCE(module.0);
        let class = w!("TeaSupInputLock");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: instance,
            hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
            lpszClassName: class,
            ..Default::default()
        };
        // Only one lock thread exists at a time; a stale registration is harmless.
        RegisterClassW(&wc);
        let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let style = if mode == LockMode::Opaque {
            WS_POPUP | WS_VISIBLE
        } else {
            WS_POPUP
        };
        let ex = if mode == LockMode::Opaque {
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW
        } else {
            WS_EX_TOOLWINDOW
        };
        let hwnd = CreateWindowExW(
            ex,
            class,
            w!("TeaSup"),
            style,
            0,
            0,
            w,
            h,
            None,
            None,
            Some(instance),
            None,
        )
        .map_err(|e| format!("overlay: {e}"))?;
        let kb_hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), Some(instance), 0)
            .map_err(|e| format!("keyboard hook: {e}"))?;
        let ms_hook = match SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), Some(instance), 0) {
            Ok(h) => h,
            Err(e) => {
                let _ = UnhookWindowsHookEx(kb_hook);
                let _ = DestroyWindow(hwnd);
                let _ = UnregisterClassW(class, Some(instance));
                return Err(format!("mouse hook: {e}"));
            }
        };
        let _ = ready.send(Ok(GetCurrentThreadId()));
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = UnhookWindowsHookEx(ms_hook);
        let _ = UnhookWindowsHookEx(kb_hook);
        let _ = DestroyWindow(hwnd);
        let _ = UnregisterClassW(class, Some(instance));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lock_modes() {
        assert_eq!(LockMode::parse(b"TRANSPARENT"), Some(LockMode::Transparent));
        assert_eq!(LockMode::parse(b"OPAQUE\r\n"), Some(LockMode::Opaque));
        assert_eq!(LockMode::parse(b"opaque"), None);
        assert_eq!(LockMode::parse(b""), None);
        assert_eq!(LockMode::parse(b"OPAQUE|1"), None);
    }

    #[test]
    fn unlocked_by_default_and_safe_to_unlock() {
        unlock();
        assert_eq!(state_text(), "unlocked");
        unlock();
        assert_eq!(state_text(), "unlocked");
    }
}
