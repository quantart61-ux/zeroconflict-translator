//! Foreground-window watcher (out-of-context WinEvent: nothing is loaded into
//! any other process). Installed only while a session runs.

use std::sync::atomic::{AtomicIsize, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_FOREGROUND, PostMessageW, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_APP,
};

/// Posted to the notify window with the new foreground HWND in `lParam`.
pub const WM_FOREGROUND: u32 = WM_APP + 2;

static HOOK: AtomicIsize = AtomicIsize::new(0);
static NOTIFY: AtomicIsize = AtomicIsize::new(0);

pub fn install(notify: HWND) -> bool {
    if HOOK.load(Ordering::SeqCst) != 0 {
        return true;
    }
    NOTIFY.store(notify.0 as isize, Ordering::SeqCst);
    let h = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        )
    };
    if h.is_invalid() {
        return false;
    }
    HOOK.store(h.0 as isize, Ordering::SeqCst);
    true
}

pub fn uninstall() {
    let h = HOOK.swap(0, Ordering::SeqCst);
    if h != 0 {
        unsafe {
            let _ = UnhookWinEvent(HWINEVENTHOOK(h as *mut _));
        }
    }
}

unsafe extern "system" fn on_event(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    let n = NOTIFY.load(Ordering::SeqCst);
    if n != 0 {
        unsafe {
            let _ = PostMessageW(Some(HWND(n as *mut _)), WM_FOREGROUND, WPARAM(0), LPARAM(hwnd.0 as isize));
        }
    }
}

/// True when a Direct3D app runs in true exclusive fullscreen, where no other
/// window can show on top. Only asks Windows (shell notification state); the
/// game itself is never touched. Borderless and windowed games return false.
pub fn exclusive_fullscreen() -> bool {
    use windows::Win32::UI::Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState};
    matches!(unsafe { SHQueryUserNotificationState() }, Ok(state) if state == QUNS_RUNNING_D3D_FULL_SCREEN)
}
