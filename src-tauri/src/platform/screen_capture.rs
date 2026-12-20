//! One-shot capture of ONE screen rectangle, for region translation.
//!
//! Called once per hotkey press. Copies the pixels the user already sees from the
//! desktop (GDI `StretchBlt` on the screen DC, like any screenshot tool). No
//! graphics hooks, nothing read from any game process. The pixels stay in RAM
//! and are wiped by the caller right after OCR.

use crate::core::region::ScreenRegion;
use std::ffi::c_void;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CAPTUREBLT, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS,
    DeleteDC, DeleteObject, GetDC, HALFTONE, HGDIOBJ, ReleaseDC, SRCCOPY, SelectObject, SetStretchBltMode,
    StretchBlt,
};
use windows::Win32::UI::WindowsAndMessaging::{SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE};

/// BGRA pixels, top-down, `width * height * 4` bytes.
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

impl Drop for Pixels {
    fn drop(&mut self) {
        // Screen content may hold private chat: wipe before freeing.
        for b in self.bgra.iter_mut() {
            // SAFETY: plain byte write; volatile so it is not optimized away.
            unsafe { std::ptr::write_volatile(b, 0) };
        }
    }
}

/// Keep our own popup out of the picture while capturing (it may sit on top of
/// the chat box). Restored right after.
struct HideFromCapture(isize);

impl HideFromCapture {
    fn new(raw: isize) -> Self {
        if raw != 0 {
            unsafe {
                let _ = SetWindowDisplayAffinity(HWND(raw as *mut _), WDA_EXCLUDEFROMCAPTURE);
            }
        }
        Self(raw)
    }
}

impl Drop for HideFromCapture {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe {
                let _ = SetWindowDisplayAffinity(HWND(self.0 as *mut _), WDA_NONE);
            }
        }
    }
}

/// Capture `region`, scaled by `scale` (1 or 2). `hide` is our popup's window.
pub fn capture(region: &ScreenRegion, scale: u32, hide: isize) -> Result<Pixels, &'static str> {
    let scale = scale.clamp(1, 2);
    let (w, h) = (region.w * scale as i32, region.h * scale as i32);
    if w <= 0 || h <= 0 {
        return Err("empty_region");
    }
    let _hidden = HideFromCapture::new(hide);
    unsafe {
        let screen = GetDC(None);
        if screen.is_invalid() {
            return Err("screen_dc");
        }
        let mem = CreateCompatibleDC(Some(screen));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // top-down rows
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let result = match CreateDIBSection(Some(mem), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
            Ok(bmp) if !bits.is_null() => {
                let old = SelectObject(mem, HGDIOBJ(bmp.0));
                SetStretchBltMode(mem, HALFTONE);
                let ok = StretchBlt(
                    mem,
                    0,
                    0,
                    w,
                    h,
                    Some(screen),
                    region.x,
                    region.y,
                    region.w,
                    region.h,
                    SRCCOPY | CAPTUREBLT,
                )
                .as_bool();
                let out = if ok {
                    let len = (w * h * 4) as usize;
                    let mut bgra = std::slice::from_raw_parts(bits as *const u8, len).to_vec();
                    // GDI leaves alpha at 0; OCR wants opaque pixels.
                    for px in bgra.as_chunks_mut::<4>().0 {
                        px[3] = 255;
                    }
                    std::ptr::write_bytes(bits as *mut u8, 0, len);
                    Ok(Pixels { width: w as u32, height: h as u32, bgra })
                } else {
                    Err("blt_failed")
                };
                SelectObject(mem, old);
                let _ = DeleteObject(HGDIOBJ(bmp.0));
                out
            }
            _ => Err("dib_failed"),
        };
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
        result
    }
}
