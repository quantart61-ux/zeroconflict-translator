//! Foreground-window capture & restore (Quick-Input focus hand-off).
//!
//! Never synthesizes input (no `SendInput`, no fake Alt press) and never touches
//! another process: only user32 focus APIs on window handles.

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId, IsWindow, SetForegroundWindow,
};

/// Current foreground window as a plain integer (0 = none).
pub fn foreground_window() -> isize {
    unsafe { GetForegroundWindow().0 as isize }
}

/// Give focus back to a previously captured window. Returns false if it is gone.
pub fn restore_foreground(raw: isize) -> bool {
    if raw == 0 {
        return false;
    }
    let h = HWND(raw as *mut _);
    unsafe {
        if !IsWindow(Some(h)).as_bool() {
            return false;
        }
        SetForegroundWindow(h).as_bool()
    }
}

/// Bring one of OUR windows to the foreground (Quick-Input). Returns true only if
/// it really is the foreground window afterwards.
///
/// Plain `SetForegroundWindow` is often refused by the foreground lock even right
/// after our hotkey. Fallback: briefly share focus state with the current foreground
/// thread (`AttachThreadInput`), activate, and detach immediately. This sends no
/// keystrokes and reads/writes nothing in the other process.
pub fn take_foreground(raw: isize) -> bool {
    if raw == 0 {
        return false;
    }
    let h = HWND(raw as *mut _);
    unsafe {
        if SetForegroundWindow(h).as_bool() && GetForegroundWindow() == h {
            return true;
        }
        let fg = GetForegroundWindow();
        if fg.0.is_null() {
            return false;
        }
        let fg_thread = GetWindowThreadProcessId(fg, None);
        let me = GetCurrentThreadId();
        if fg_thread == 0 || fg_thread == me {
            return GetForegroundWindow() == h;
        }
        let attached = AttachThreadInput(me, fg_thread, true).as_bool();
        let _ = BringWindowToTop(h);
        let _ = SetForegroundWindow(h);
        if attached {
            let _ = AttachThreadInput(me, fg_thread, false);
        }
        GetForegroundWindow() == h
    }
}
