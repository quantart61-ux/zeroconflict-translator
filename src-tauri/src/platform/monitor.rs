//! Active-monitor lookup (work area in physical px + effective DPI scale).

use crate::core::placement::Rect;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint,
    MonitorFromWindow,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

/// Work area + scale of the monitor holding `hwnd` (primary if `hwnd` is 0/invalid).
pub fn monitor_for_window(raw: isize) -> (Rect, f64) {
    work_and_scale(unsafe { MonitorFromWindow(HWND(raw as *mut _), MONITOR_DEFAULTTOPRIMARY) })
}

/// Work area + scale of the monitor under a screen point (nearest if none).
pub fn monitor_for_point(x: i32, y: i32) -> (Rect, f64) {
    work_and_scale(unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) })
}

/// Whole monitor (not just the work area) under a screen point + its scale.
pub fn bounds_for_point(x: i32, y: i32) -> (Rect, f64) {
    let hmon = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) };
    let (_, scale) = work_and_scale(hmon);
    let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    let rect = if unsafe { GetMonitorInfoW(hmon, &mut info) }.as_bool() {
        let r = info.rcMonitor;
        Rect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top }
    } else {
        Rect { x: 0, y: 0, w: 1920, h: 1080 }
    };
    (rect, scale)
}

fn work_and_scale(hmon: HMONITOR) -> (Rect, f64) {
    unsafe {
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let rect = if GetMonitorInfoW(hmon, &mut info).as_bool() {
            let r = info.rcWork;
            Rect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top }
        } else {
            Rect { x: 0, y: 0, w: 1920, h: 1080 }
        };
        let (mut dx, mut dy) = (96u32, 96u32);
        let scale = if GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy).is_ok() && dx > 0 {
            f64::from(dx) / 96.0
        } else {
            1.0
        };
        (rect, scale)
    }
}
