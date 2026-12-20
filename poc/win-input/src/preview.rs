//! Preview box: plain Win32 + GDI, never takes focus, click-through, hidden
//! from Alt+Tab. It only shows state; it never owns or edits the text.

use std::cell::RefCell;
use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateFontW, CreateSolidBrush, DEFAULT_CHARSET, DRAW_TEXT_FORMAT, DT_CALCRECT, DT_END_ELLIPSIS, DT_WORDBREAK, GetDC, ReleaseDC,
    DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW, EndPaint, FF_DONTCARE, FW_NORMAL,
    FW_SEMIBOLD, FillRect, GetMonitorInfoW, HDC, HFONT, InvalidateRect, MONITOR_DEFAULTTOPRIMARY, MONITORINFO,
    MonitorFromWindow, OUT_DEFAULT_PRECIS, PAINTSTRUCT, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, HWND_TOPMOST, LWA_ALPHA, SW_HIDE, SWP_NOACTIVATE, SWP_SHOWWINDOW, SetLayeredWindowAttributes,
    SetWindowPos, ShowWindow,
};
use windows::core::w;

// Sizes below are at 96 DPI (100 %); `px` scales them to the monitor's DPI.
const WIDTH: i32 = 680;
/// Main line: one line high at least, six at most (the 200-character buffer
/// always fits, so the whole sentence Enter sends is visible).
const LINE: i32 = 38;
const MAX_LINES: i32 = 6;
const MAIN_SIZE: i32 = 28;
const SUB_H: i32 = 32;
const MAIN_FLAGS: DRAW_TEXT_FORMAT = DRAW_TEXT_FORMAT(DT_LEFT.0 | DT_WORDBREAK.0 | DT_NOPREFIX.0);
const SUB_FLAGS: DRAW_TEXT_FORMAT =
    DRAW_TEXT_FORMAT(DT_LEFT.0 | DT_SINGLELINE.0 | DT_VCENTER.0 | DT_END_ELLIPSIS.0 | DT_NOPREFIX.0);

#[derive(Debug, Clone, Default)]
pub struct Content {
    /// Big line: the sentence Enter will send.
    pub main: String,
    /// Small line: what was typed / hints / mode.
    pub sub: String,
    /// True when every typed word was understood (gold marker).
    pub phrase: bool,
}

thread_local! {
    static CONTENT: RefCell<Content> = RefCell::new(Content::default());
    /// Height of the main text block for the current content.
    static MAIN_H: RefCell<i32> = const { RefCell::new(LINE) };
    /// DPI of the monitor the box is on (96 = 100 %).
    static DPI: RefCell<u32> = const { RefCell::new(96) };
}

/// Scale a 96-DPI size to the current monitor.
fn px(v: i32) -> i32 {
    DPI.with(|d| scale(v, *d.borrow()))
}

fn scale(v: i32, dpi: u32) -> i32 {
    (v * dpi as i32 + 48) / 96
}

fn main_text(content: &Content) -> String {
    format!("{}{}", if content.phrase { "● " } else { "" }, content.main)
}

/// Height the main text needs when wrapped to the box width.
fn measure(hwnd: HWND, text: &str) -> i32 {
    let mut buf: Vec<u16> = text.encode_utf16().collect();
    let mut rc = RECT { left: 0, top: 0, right: px(WIDTH - 32), bottom: 0 };
    unsafe {
        let hdc = GetDC(Some(hwnd));
        let f = font(px(MAIN_SIZE), FW_SEMIBOLD.0);
        let old = SelectObject(hdc, f.into());
        DrawTextW(hdc, &mut buf, &mut rc, MAIN_FLAGS | DT_CALCRECT);
        SelectObject(hdc, old);
        let _ = DeleteObject(f.into());
        ReleaseDC(Some(hwnd), hdc);
    }
    rc.bottom.clamp(px(LINE), px(LINE * MAX_LINES))
}

pub fn init(hwnd: HWND) {
    unsafe {
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 238, LWA_ALPHA);
    }
}

/// Show `content` near the bottom of the monitor that holds `anchor`.
pub fn show(hwnd: HWND, anchor: HWND, content: Content) {
    let mon = unsafe { MonitorFromWindow(anchor, MONITOR_DEFAULTTOPRIMARY) };
    let (mut dx, mut dy) = (96u32, 96u32);
    let dpi = if unsafe { GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) }.is_ok() { dx.clamp(96, 480) } else { 96 };
    DPI.with(|d| *d.borrow_mut() = dpi);
    let main_h = measure(hwnd, &main_text(&content));
    MAIN_H.with(|h| *h.borrow_mut() = main_h);
    CONTENT.with(|c| *c.borrow_mut() = content);
    let height = px(10) + main_h + px(SUB_H + 6);
    let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    let work = unsafe {
        if GetMonitorInfoW(mon, &mut mi).as_bool() { mi.rcWork } else { RECT { left: 0, top: 0, right: 1280, bottom: 720 } }
    };
    let width = px(WIDTH).min(work.right - work.left);
    let x = work.left + ((work.right - work.left) - width) / 2;
    // The bottom edge stays put; a longer sentence grows the box upward.
    let y = work.top + ((work.bottom - work.top) * 72) / 100 + px(10 + LINE + SUB_H + 6) - height;
    unsafe {
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, width, height, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        let _ = InvalidateRect(Some(hwnd), None, true);
    }
}

pub fn hide(hwnd: HWND) {
    CONTENT.with(|c| *c.borrow_mut() = Content::default());
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
}

fn font(size: i32, weight: u32) -> HFONT {
    unsafe {
        CreateFontW(
            size,
            0,
            0,
            0,
            weight as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            FF_DONTCARE.0 as u32,
            w!("Segoe UI"),
        )
    }
}

fn draw(hdc: HDC, text: &str, rect: &mut RECT, size: i32, weight: u32, color: u32, flags: DRAW_TEXT_FORMAT) {
    let mut buf: Vec<u16> = text.encode_utf16().collect();
    unsafe {
        let f = font(size, weight);
        let old = SelectObject(hdc, f.into());
        SetTextColor(hdc, COLORREF(color));
        DrawTextW(hdc, &mut buf, rect, flags);
        SelectObject(hdc, old);
        let _ = DeleteObject(f.into());
    }
}

pub fn paint(hwnd: HWND) {
    let content = CONTENT.with(|c| c.borrow().clone());
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);
        // Dark glass base (#16181D) with a thin accent bar on the left.
        let bg = CreateSolidBrush(COLORREF(0x001D_1816));
        FillRect(hdc, &rc, bg);
        let _ = DeleteObject(bg.into());
        let accent = CreateSolidBrush(COLORREF(if content.phrase { 0x00C8_A23C } else { 0x0090_8A84 }));
        FillRect(hdc, &RECT { left: 0, top: 0, right: px(4), bottom: rc.bottom }, accent);
        let _ = DeleteObject(accent.into());

        SetBkMode(hdc, TRANSPARENT);
        let main_h = MAIN_H.with(|h| *h.borrow());
        let mut main_rc = RECT { left: px(18), top: px(10), right: rc.right - px(14), bottom: px(10) + main_h };
        draw(hdc, &main_text(&content), &mut main_rc, px(MAIN_SIZE), FW_SEMIBOLD.0, 0x00F2_EEEA, MAIN_FLAGS);
        let mut sub_rc = RECT { left: px(18), top: px(10) + main_h, right: rc.right - px(14), bottom: rc.bottom - px(6) };
        draw(hdc, &content.sub, &mut sub_rc, px(17), FW_NORMAL.0, 0x00A8_A29C, SUB_FLAGS);
        let _ = EndPaint(hwnd, &ps);
    }
}

#[cfg(test)]
mod tests {
    use super::scale;

    #[test]
    fn sizes_follow_dpi() {
        assert_eq!(scale(680, 96), 680);
        assert_eq!(scale(680, 120), 850);
        assert_eq!(scale(38, 144), 57);
        assert_eq!(scale(17, 120), 21);
    }
}
