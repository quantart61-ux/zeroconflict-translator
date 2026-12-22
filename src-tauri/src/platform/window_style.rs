//! Win32 extended-style flags for the two overlay windows.
//!
//! - Toast: TOPMOST | NOACTIVATE | TRANSPARENT | TOOLWINDOW | LAYERED
//!   (click-through, never focused, hidden from Alt+Tab). TRANSPARENT is lifted
//!   only while the cursor is over a card, so the wheel can scroll it.
//! - Quick-Input: TOPMOST | TOOLWINDOW (focusable while open).

use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, HWND_TOPMOST, LWA_ALPHA, SW_HIDE, SWP_FRAMECHANGED, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT,
};

fn hwnd(raw: isize) -> HWND {
    HWND(raw as *mut _)
}

fn set_ex_style(raw: isize, add: u32, remove: u32) -> u32 {
    let h = hwnd(raw);
    unsafe {
        let old = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        let new = (old | add) & !remove;
        if new != old {
            SetWindowLongPtrW(h, GWL_EXSTYLE, new as isize);
        }
        old
    }
}

/// Make the toast click-through, non-activating and absent from Alt+Tab/taskbar.
pub fn apply_toast_style(raw: isize) {
    let add = WS_EX_TOPMOST.0 | WS_EX_NOACTIVATE.0 | WS_EX_TRANSPARENT.0 | WS_EX_TOOLWINDOW.0 | WS_EX_LAYERED.0;
    let old = set_ex_style(raw, add, WS_EX_APPWINDOW.0);
    unsafe {
        if old & WS_EX_LAYERED.0 == 0 {
            // A freshly layered window is invisible until its alpha is set.
            let _ = SetLayeredWindowAttributes(hwnd(raw), COLORREF(0), 255, LWA_ALPHA);
        }
        let _ = SetWindowPos(
            hwnd(raw),
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

/// Quick-Input: topmost tool window that CAN take keyboard focus.
pub fn apply_quick_input_style(raw: isize) {
    set_ex_style(
        raw,
        WS_EX_TOPMOST.0 | WS_EX_TOOLWINDOW.0,
        WS_EX_APPWINDOW.0 | WS_EX_NOACTIVATE.0 | WS_EX_TRANSPARENT.0,
    );
    unsafe {
        let _ = SetWindowPos(
            hwnd(raw),
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

/// Position (physical px) and show WITHOUT activating (no focus steal).
pub fn show_at_no_activate(raw: isize, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        let _ = SetWindowPos(hwnd(raw), Some(HWND_TOPMOST), x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }
}

/// Position (physical px) and keep topmost; activation handled by the caller.
pub fn place_topmost(raw: isize, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        let _ = SetWindowPos(hwnd(raw), Some(HWND_TOPMOST), x, y, w, h, SWP_NOACTIVATE);
    }
}

pub fn hide(raw: isize) {
    unsafe {
        let _ = ShowWindow(hwnd(raw), SW_HIDE);
    }
}

/// Read popup: click-through (normal) or able to take the mouse wheel while the
/// cursor is over a card. NOACTIVATE stays either way: never takes keyboard focus.
pub fn set_click_through(raw: isize, on: bool) {
    if on {
        set_ex_style(raw, WS_EX_TRANSPARENT.0, 0);
    } else {
        set_ex_style(raw, 0, WS_EX_TRANSPARENT.0);
    }
}

/// Move without resizing, re-ordering or activating (follow-the-cursor popup).
pub fn move_no_activate(raw: isize, x: i32, y: i32) {
    unsafe {
        let _ = SetWindowPos(hwnd(raw), None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
    }
}