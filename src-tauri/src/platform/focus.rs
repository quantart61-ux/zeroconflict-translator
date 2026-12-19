//! Foreground-window capture & restore (Quick-Input focus hand-off).

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsWindow, SetForegroundWindow};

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
