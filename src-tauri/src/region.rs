//! Screen-region translation: the second input source (one-shot OCR).
//!
//! - Region hotkey: capture the saved region ONCE, OCR it locally, translate,
//!   show the popup. First time (no region yet): open the picker instead.
//! - Pick hotkey / Settings button: open the picker, a full-monitor dimmed
//!   window where the user drags a box around the chat. It takes focus while
//!   open (like the quick bar) and gives it back on pick or Esc.
//!
//! Never continuous: one capture per press, pixels wiped right after OCR.

use crate::app_state::{AppState, RwExt};
use crate::core::region::{ScreenRegion, ocr_candidates, ocr_scale};
use crate::platform::{cursor, focus, monitor, ocr, screen_capture, window_style};
use crate::windows::{TOAST, raw_hwnd};
use crate::{inbound, toast};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const REGION: &str = "region";

/// One capture at a time; extra presses while reading are ignored.
static BUSY: AtomicBool = AtomicBool::new(false);
/// Window that had focus before the picker opened.
static PREV_FOREGROUND: AtomicIsize = AtomicIsize::new(0);
/// Let the picker window disappear from the screen before capturing.
const AFTER_PICK_MS: u64 = 150;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PickerOpen {
    ui_lang: crate::core::settings::UiLang,
    /// The saved region relative to this monitor, in CSS px (shown as a hint).
    current: Option<[f64; 4]>,
}

/// Region hotkey.
pub fn translate(app: &AppHandle) {
    match app.state::<AppState>().settings_snapshot().region {
        Some(r) => run(app, r),
        None => open_picker(app),
    }
}

/// Capture `region` once, read it, translate it.
pub fn run(app: &AppHandle, region: ScreenRegion) {
    if BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    let s = app.state::<AppState>().settings_snapshot();
    let toast_hwnd = app.get_webview_window(TOAST).as_ref().and_then(raw_hwnd).unwrap_or(0);
    let app = app.clone();
    std::thread::spawn(move || {
        let result = (|| -> Result<Vec<String>, &'static str> {
            let installed = ocr::installed_langs();
            if installed.is_empty() {
                return Err("ocr_unavailable");
            }
            let candidates = ocr_candidates(&installed, s.native_lang);
            let pixels = screen_capture::capture(&region, ocr_scale(&region, ocr::max_dimension()), toast_hwnd)
                .map_err(|_| "capture_failed")?;
            ocr::read(&pixels, &candidates)
            // `pixels` dropped (and wiped) here.
        })();
        BUSY.store(false, Ordering::SeqCst);
        match result {
            Ok(lines) => inbound::on_region_text(&app, &lines),
            Err(code) => {
                if code == "capture_failed" || code == "ocr_failed" {
                    crate::app_state::log_error(code, "ocr");
                }
                toast::show_error(&app, s.target_lang.badge(), s.native_lang.badge(), code, None, "ocr");
            }
        }
    });
}

fn picker_window(app: &AppHandle) -> Option<WebviewWindow> {
    if let Some(w) = app.get_webview_window(REGION) {
        return Some(w);
    }
    let w = WebviewWindowBuilder::new(app, REGION, WebviewUrl::App("region.html".into()))
        .title("ZeroConflict Region")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .focused(false)
        .visible(false)
        .build()
        .ok()?;
    if let Some(h) = raw_hwnd(&w) {
        window_style::apply_quick_input_style(h);
    }
    Some(w)
}

/// Open the picker on the monitor under the mouse pointer.
pub fn open_picker(app: &AppHandle) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(w) = picker_window(&app2) else { return };
        let Some(h) = raw_hwnd(&w) else { return };
        let fg = focus::foreground_window();
        PREV_FOREGROUND.store(if fg == h { 0 } else { fg }, Ordering::SeqCst);
        let at = cursor::position().unwrap_or((0, 0));
        let (mon, scale) = monitor::bounds_for_point(at.0, at.1);
        window_style::show_at_no_activate(h, mon.x, mon.y, mon.w, mon.h);
        window_style::show_at_no_activate(h, mon.x, mon.y, mon.w, mon.h);
        if !focus::take_foreground(h) {
            window_style::hide(h);
            let s = app2.state::<AppState>().settings_snapshot();
            toast::show_error(&app2, s.target_lang.badge(), s.native_lang.badge(), "focus_denied", None, "app");
            return;
        }
        let _ = AsRef::<tauri::Webview>::as_ref(&w).set_focus();
        let s = app2.state::<AppState>().settings_snapshot();
        let current = s.region.map(|r| {
            [
                f64::from(r.x - mon.x) / scale,
                f64::from(r.y - mon.y) / scale,
                f64::from(r.w) / scale,
                f64::from(r.h) / scale,
            ]
        });
        let _ = app2.emit_to(REGION, "region:open", PickerOpen { ui_lang: s.ui_lang, current });
    });
}

fn close_picker(app: &AppHandle) {
    if let Some(h) = app.get_webview_window(REGION).as_ref().and_then(raw_hwnd) {
        window_style::hide(h);
    }
    let prev = PREV_FOREGROUND.swap(0, Ordering::SeqCst);
    if prev != 0 {
        focus::restore_foreground(prev);
    }
}

/// The user drew a box (CSS px of the picker window). Save it, then read it.
pub fn on_picked(app: &AppHandle, window: &WebviewWindow, x: f64, y: f64, w: f64, h: f64) -> Result<(), &'static str> {
    let origin = window.outer_position().map_err(|_| "invalid_region")?;
    let scale = window.scale_factor().unwrap_or(1.0);
    let region = ScreenRegion::from_css((origin.x, origin.y), scale, x, y, w, h).ok_or("invalid_region")?;
    close_picker(app);
    let state = app.state::<AppState>();
    {
        let mut s = state.settings.write_safe();
        s.region = Some(region);
    }
    if state.settings_store.save(&state.settings_snapshot()).is_err() {
        crate::app_state::log_error("settings_save", "-");
    }
    crate::commands::notify_settings_changed(app);
    let app2 = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(AFTER_PICK_MS));
        run(&app2, region);
    });
    Ok(())
}

pub fn on_cancel(app: &AppHandle) {
    close_picker(app);
}

/// OCR languages installed in Windows (shown in Settings).
pub fn installed_langs() -> Vec<crate::core::lang::Lang> {
    // WinRT is called from a fresh worker thread (multithreaded apartment).
    std::thread::spawn(ocr::installed_langs).join().unwrap_or_default()
}
