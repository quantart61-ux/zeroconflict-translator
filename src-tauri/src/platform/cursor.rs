//! Mouse cursor position (physical px), read on demand. No hooks.

use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

pub fn position() -> Option<(i32, i32)> {
    let mut p = POINT::default();
    // SAFETY: writes one POINT we own.
    unsafe { GetCursorPos(&mut p) }.ok().map(|()| (p.x, p.y))
}
