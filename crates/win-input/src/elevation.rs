//! Does Windows let our keys reach this window? Not when the window runs at a
//! higher integrity level than us, typically a game started "as
//! administrator": User Interface Privilege Isolation (UIPI) then drops every
//! key we send, and `SendInput` still reports success, so a failed send cannot
//! be seen afterwards.
//!
//! The check never opens the game's process (no handle, no token read). It
//! posts one message, registered under our own name, to the window. UIPI
//! refuses such a message from a lower level with `ERROR_ACCESS_DENIED`; a
//! window that does get it does not know the name and passes it to
//! `DefWindowProc`, which ignores it. Called once per session start, when the
//! user presses the hotkey. Checked on Windows 11 against Task Manager
//! (elevated: refused) and a normal window (accepted).
//!
//! Any other outcome (closed window, unknown error) counts as "not blocked":
//! the session then runs exactly as before this check existed.

use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, RegisterWindowMessageW};
use windows::core::w;

/// True only when Windows refused our message because `target` runs at a
/// higher integrity level.
pub fn input_blocked(target: HWND) -> bool {
    if target.is_invalid() {
        return false;
    }
    let msg = unsafe { RegisterWindowMessageW(w!("ZeroConflict.UipiProbe")) };
    if msg == 0 {
        return false;
    }
    match unsafe { PostMessageW(Some(target), msg, WPARAM(0), LPARAM(0)) } {
        Ok(()) => false,
        Err(e) => e.code() == ERROR_ACCESS_DENIED.to_hresult(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_POPUP};

    #[test]
    fn a_window_at_our_level_is_not_blocked() {
        let hwnd = unsafe { CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!(""), WS_POPUP, 0, 0, 1, 1, None, None, None, None) }.unwrap();
        assert!(!input_blocked(hwnd));
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn a_closed_or_missing_window_is_not_reported_as_blocked() {
        assert!(!input_blocked(HWND::default()));
        let hwnd = unsafe { CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!(""), WS_POPUP, 0, 0, 1, 1, None, None, None, None) }.unwrap();
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
        assert!(!input_blocked(hwnd));
    }
}
