//! Screen-region translation: the second input source (one-shot OCR).
//!
//! - Region hotkey: capture the saved region ONCE, OCR it locally, translate,
//!   show the popup. First time (no region yet): open the picker instead.
//! - Pick hotkey / Settings button: open the picker, a full-monitor dimmed
//!   window where the user drags a box around the chat. It takes focus while
//!   open (like the quick bar) and gives it back on pick or Esc. It always has
//!   a way out on the Rust side (see "picker life cycle" below).
//!
//! Never continuous: one capture per press, pixels wiped right after OCR.

use crate::app_state::{AppState, HotkeyAction, LockExt, RwExt};
use crate::core::region::{ScreenRegion, ocr_candidates, ocr_scale};
use crate::platform::{cursor, focus, monitor, ocr, screen_capture, window_style};
use crate::windows::{TOAST, raw_hwnd};
use crate::{inbound, toast};
use serde::Serialize;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

pub const REGION: &str = "region";

/// One capture at a time; extra presses while reading are ignored.
static BUSY: AtomicBool = AtomicBool::new(false);
/// Window that had focus before the picker opened.
static PREV_FOREGROUND: AtomicIsize = AtomicIsize::new(0);
/// Let the picker window disappear from the screen before capturing.
const AFTER_PICK_MS: u64 = 150;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PickerOpen {
    /// Echoed back by the page in region_ready, so a late answer for an
    /// older picker is ignored.
    session: u64,
    ui_lang: crate::core::settings::UiLang,
    /// The saved region relative to this monitor, in CSS px (shown as a hint).
    current: Option<[f64; 4]>,
}

/// Region hotkey. While the picker is open it closes it instead.
pub fn translate(app: &AppHandle) {
    if is_open() {
        request_close(app);
        return;
    }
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
            let candidates = ocr_candidates(&installed, s.native_lang, &s.enabled_target_langs);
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

// ------------------------------------------------------------------ picker life cycle
//
// The picker covers the whole monitor, stays on top and holds the keyboard, so
// it must never be left on screen with no way out. Every way out lives here on
// the Rust side and works even if the page never loads or hangs:
//   1. Esc is a temporary global hotkey while the picker is shown.
//   2. Pressing the region hotkey again closes it.
//   3. The window is shown only after the page reports it has drawn; no report
//      within READY_TIMEOUT closes it (it was never on screen) with a message.
//   4. Closed after IDLE_CLOSE with no mouse movement, or when another window
//      takes the foreground.
//   5. The tray menu has a "Close region picker" item while it is open.

/// A picker is open (waiting for the page, or shown).
static OPEN: AtomicBool = AtomicBool::new(false);
/// The picker window is on screen.
static SHOWN: AtomicBool = AtomicBool::new(false);
/// Bumped on every open and close, so timers from an older picker do nothing.
static SESSION: AtomicU64 = AtomicU64::new(0);
/// What the page needs to draw, kept until it is closed: the page asks for it
/// when it loads, in case it missed the open event.
static PENDING: Mutex<Option<PickerOpen>> = Mutex::new(None);
/// Monitor the picker covers (physical px): x, y, w, h.
static MONITOR: Mutex<Option<[i32; 4]>> = Mutex::new(None);
/// Shortcut id of the temporary Esc hotkey, 0 when not registered.
static ESC_ID: AtomicU32 = AtomicU32::new(0);

const READY_TIMEOUT: Duration = Duration::from_millis(2000);
const IDLE_CLOSE: Duration = Duration::from_secs(20);
const WATCH_EVERY: Duration = Duration::from_millis(250);
/// Another window in front this long closes the picker.
const FOCUS_LOST_CLOSE: Duration = Duration::from_millis(1000);

pub fn is_open() -> bool {
    OPEN.load(Ordering::SeqCst)
}

/// Open the picker on the monitor under the mouse pointer, or close it if it
/// is already open (pressing the hotkey again is a way out).
pub fn open_picker(app: &AppHandle) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        if OPEN.load(Ordering::SeqCst) {
            close_now(&app2, true);
            return;
        }
        let Some(w) = picker_window(&app2) else { return };
        let Some(h) = raw_hwnd(&w) else { return };
        let fg = focus::foreground_window();
        PREV_FOREGROUND.store(if fg == h { 0 } else { fg }, Ordering::SeqCst);
        let at = cursor::position().unwrap_or((0, 0));
        let (mon, scale) = monitor::bounds_for_point(at.0, at.1);
        let s = app2.state::<AppState>().settings_snapshot();
        let current = s.region.map(|r| {
            [
                f64::from(r.x - mon.x) / scale,
                f64::from(r.y - mon.y) / scale,
                f64::from(r.w) / scale,
                f64::from(r.h) / scale,
            ]
        });
        let session = SESSION.fetch_add(1, Ordering::SeqCst) + 1;
        let payload = PickerOpen { session, ui_lang: s.ui_lang, current };
        *PENDING.guard() = Some(payload.clone());
        *MONITOR.guard() = Some([mon.x, mon.y, mon.w, mon.h]);
        SHOWN.store(false, Ordering::SeqCst);
        OPEN.store(true, Ordering::SeqCst);
        // Nothing is on screen yet. The page shows the picker by answering
        // with region_ready (from this event, or from region_state if it was
        // still loading and missed it).
        let _ = app2.emit_to(REGION, "region:open", payload);
        crate::tray::refresh(&app2);
        let app3 = app2.clone();
        std::thread::spawn(move || {
            std::thread::sleep(READY_TIMEOUT);
            if OPEN.load(Ordering::SeqCst) && !SHOWN.load(Ordering::SeqCst) && SESSION.load(Ordering::SeqCst) == session {
                let app4 = app3.clone();
                let _ = app3.run_on_main_thread(move || {
                    if SESSION.load(Ordering::SeqCst) != session || SHOWN.load(Ordering::SeqCst) {
                        return;
                    }
                    close_now(&app4, false);
                    crate::app_state::log_error("region_not_ready", "-");
                    let s = app4.state::<AppState>().settings_snapshot();
                    toast::show_error(&app4, s.target_lang.badge(), s.native_lang.badge(), "region_not_ready", None, "app");
                });
            }
        });
    });
}

/// The page has the open data (for when it missed the event while loading).
pub fn pending() -> Option<PickerOpen> {
    PENDING.guard().clone()
}

/// The page has drawn the picker for `session`: put it on screen, take the
/// keyboard, arm Esc and the idle watch.
pub fn on_ready(app: &AppHandle, session: u64) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        if !OPEN.load(Ordering::SeqCst) || SHOWN.load(Ordering::SeqCst) || SESSION.load(Ordering::SeqCst) != session {
            return;
        }
        let Some(w) = app2.get_webview_window(REGION) else { return };
        let Some(h) = raw_hwnd(&w) else { return };
        let Some([x, y, mw, mh]) = *MONITOR.guard() else { return };
        window_style::show_at_no_activate(h, x, y, mw, mh);
        window_style::show_at_no_activate(h, x, y, mw, mh);
        SHOWN.store(true, Ordering::SeqCst);
        if !focus::take_foreground(h) {
            close_now(&app2, true);
            let s = app2.state::<AppState>().settings_snapshot();
            toast::show_error(&app2, s.target_lang.badge(), s.native_lang.badge(), "focus_denied", None, "app");
            return;
        }
        let _ = AsRef::<tauri::Webview>::as_ref(&w).set_focus();
        register_escape(&app2);
        watch(&app2, session, h);
    });
}

/// Esc as a global hotkey while the picker is shown, so it closes even if the
/// page is not answering. One key, only while open; not a keyboard hook.
fn register_escape(app: &AppHandle) {
    let Ok(sc) = "Escape".parse::<Shortcut>() else { return };
    if app.global_shortcut().register(sc).is_ok() {
        app.state::<AppState>().hotkeys.guard().insert(sc.id(), HotkeyAction::RegionClose);
        ESC_ID.store(sc.id(), Ordering::SeqCst);
    }
}

fn unregister_escape(app: &AppHandle) {
    let id = ESC_ID.swap(0, Ordering::SeqCst);
    if id == 0 {
        return;
    }
    if let Ok(sc) = "Escape".parse::<Shortcut>() {
        let _ = app.global_shortcut().unregister(sc);
    }
    app.state::<AppState>().hotkeys.guard().remove(&id);
}

/// Close after IDLE_CLOSE without mouse movement, or when another window has
/// been in front for FOCUS_LOST_CLOSE (then focus is left where the user put it).
fn watch(app: &AppHandle, session: u64, hwnd: isize) {
    let app = app.clone();
    std::thread::spawn(move || {
        let mut last = cursor::position();
        let mut moved_at = Instant::now();
        let mut away_since: Option<Instant> = None;
        loop {
            std::thread::sleep(WATCH_EVERY);
            if SESSION.load(Ordering::SeqCst) != session || !OPEN.load(Ordering::SeqCst) {
                return;
            }
            let now = Instant::now();
            let p = cursor::position();
            if p != last {
                last = p;
                moved_at = now;
            }
            let away = focus::foreground_window() != hwnd;
            away_since = if away { away_since.or(Some(now)) } else { None };
            let idle = now.duration_since(moved_at) >= IDLE_CLOSE;
            let lost = away_since.is_some_and(|t| now.duration_since(t) >= FOCUS_LOST_CLOSE);
            if idle || lost {
                request_close_session(&app, session, !lost);
                return;
            }
        }
    });
}

fn request_close_session(app: &AppHandle, session: u64, restore: bool) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        if SESSION.load(Ordering::SeqCst) == session {
            close_now(&app2, restore);
        }
    });
}

/// Close the picker from anywhere (Esc hotkey, tray, page).
pub fn request_close(app: &AppHandle) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || close_now(&app2, true));
}

/// Main thread only. `restore` gives focus back to the window used before.
fn close_now(app: &AppHandle, restore: bool) {
    let was_open = OPEN.swap(false, Ordering::SeqCst);
    SHOWN.store(false, Ordering::SeqCst);
    SESSION.fetch_add(1, Ordering::SeqCst);
    *PENDING.guard() = None;
    unregister_escape(app);
    if let Some(h) = app.get_webview_window(REGION).as_ref().and_then(raw_hwnd) {
        window_style::hide(h);
    }
    let _ = app.emit_to(REGION, "region:close", ());
    let prev = PREV_FOREGROUND.swap(0, Ordering::SeqCst);
    if restore && prev != 0 {
        focus::restore_foreground(prev);
    }
    if was_open {
        crate::tray::refresh(app);
    }
}

/// The user drew a box (CSS px of the picker window). Save it, then read it.
pub fn on_picked(app: &AppHandle, window: &WebviewWindow, x: f64, y: f64, w: f64, h: f64) -> Result<(), &'static str> {
    let origin = window.outer_position().map_err(|_| "invalid_region")?;
    let scale = window.scale_factor().unwrap_or(1.0);
    let region = ScreenRegion::from_css((origin.x, origin.y), scale, x, y, w, h).ok_or("invalid_region")?;
    request_close(app);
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
    request_close(app);
}

/// OCR languages installed in Windows (shown in Settings).
pub fn installed_langs() -> Vec<crate::core::lang::Lang> {
    // WinRT is called from a fresh worker thread (multithreaded apartment).
    std::thread::spawn(ocr::installed_langs).join().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The picker's way out depends on Esc being a valid global shortcut.
    #[test]
    fn escape_parses_as_a_shortcut() {
        let sc = "Escape".parse::<Shortcut>().expect("Escape shortcut");
        assert_ne!(sc.id(), 0);
    }
}
