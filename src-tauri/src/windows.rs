//! Window lifecycle: Toast (click-through, never focused), Quick-Input (focus
//! hand-off), Settings (normal window, created lazily and destroyed on close).

use crate::app_state::{AppState, LockExt};
use crate::core::placement::{quick_input_placement, toast_placement, toast_placement_at};
use crate::core::router::target_cycle;
use crate::i18n::t;
use crate::platform::{focus, monitor, send_input, window_style};
use serde::Serialize;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

pub const TOAST: &str = "toast";
pub const QUICK_INPUT: &str = "quick-input";
pub const SETTINGS: &str = "settings";

pub fn raw_hwnd(w: &WebviewWindow) -> Option<isize> {
    w.hwnd().ok().map(|h| h.0 as isize)
}

/// Pre-create the two overlay windows hidden (instant show later).
pub fn create_overlays(app: &AppHandle) -> tauri::Result<()> {
    let toast = WebviewWindowBuilder::new(app, TOAST, WebviewUrl::App("toast.html".into()))
        .title("ZeroConflict Toast")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .focusable(false)
        .focused(false)
        .visible(false)
        .inner_size(380.0, 320.0)
        .build()?;
    toast.set_ignore_cursor_events(true)?;
    if let Some(h) = raw_hwnd(&toast) {
        window_style::apply_toast_style(h);
    }

    let quick = WebviewWindowBuilder::new(app, QUICK_INPUT, WebviewUrl::App("quick-input.html".into()))
        .title("ZeroConflict Quick Input")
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
        .inner_size(520.0, 120.0)
        .build()?;
    if let Some(h) = raw_hwnd(&quick) {
        window_style::apply_quick_input_style(h);
    }
    let handle = app.clone();
    let bar_hwnd = raw_hwnd(&quick).unwrap_or(0);
    quick.on_window_event(move |ev| {
        // Clicking back into the game closes the bar (draft kept, no focus juggling).
        // `Focused(false)` also fires when focus merely moves from the frame into the
        // WebView2 child window, so only close if, a moment later, the foreground
        // window really is something else.
        if let WindowEvent::Focused(false) = ev {
            let state = handle.state::<AppState>();
            let session = {
                let qi = state.quick_input.guard();
                if !qi.open {
                    return;
                }
                qi.session
            };
            let app2 = handle.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(BLUR_CHECK_MS));
                let app3 = app2.clone();
                let _ = app2.run_on_main_thread(move || {
                    let state = app3.state::<AppState>();
                    let still_open = {
                        let qi = state.quick_input.guard();
                        qi.open && qi.session == session
                    };
                    if still_open && focus::foreground_window() != bar_hwnd {
                        dismiss_quick_input(&app3, false, false);
                    }
                });
            });
        }
    });
    Ok(())
}

/// Delay before acting on a Quick-Input blur (see the `Focused(false)` handler above).
const BLUR_CHECK_MS: u64 = 120;

/// Show the toast window at the configured corner of the active monitor, without
/// activation, then hand the payload to the webview. Both run in order on the main
/// thread, so the content never appears at a stale position.
pub fn place_and_show_toast<T: Serialize + Clone + Send + 'static>(app: &AppHandle, payload: T) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(w) = app2.get_webview_window(TOAST) else { return };
        let Some(h) = raw_hwnd(&w) else { return };
        let s = app2.state::<AppState>().settings_snapshot();
        let track_state = app2.state::<AppState>();
        let (pinned, shown_origin) = {
            let t = track_state.toast_track.guard();
            (t.pinned, t.visible.then_some(t.origin))
        };
        let cursor = crate::platform::cursor::position();
        let (rect, scale) = match (s.toast_motion, cursor) {
            (crate::core::settings::ToastMotion::Follow, Some(at)) => monitor::monitor_for_point(at.0, at.1),
            _ => monitor::monitor_for_window(focus::foreground_window()),
        };
        let mut p = match s.toast_custom {
            Some(point) => toast_placement_at(rect, scale, point),
            None => toast_placement(rect, scale, s.toast_corner, s.toast_margin_pct),
        };
        if let (crate::core::settings::ToastMotion::Follow, Some(at)) = (s.toast_motion, cursor) {
            // A pinned popup stays where it is; otherwise next to the cursor.
            (p.x, p.y) = match (pinned, shown_origin) {
                (true, Some(o)) => o,
                _ => crate::toast_track::follow_target(at, None, scale, p.w),
            };
        }
        // Twice: moving across monitors triggers a DPI change that may resize the window.
        window_style::show_at_no_activate(h, p.x, p.y, p.w, p.h);
        window_style::show_at_no_activate(h, p.x, p.y, p.w, p.h);
        crate::toast_track::on_shown(&app2, h, (p.x, p.y), scale);
        let _ = app2.emit_to(TOAST, "toast:show", payload);
    });
}

/// Hide the toast window, but only if no toast newer than `last_id` was shown
/// meanwhile (`None` = hide unconditionally). Checked on the main thread, in the
/// same queue as [`place_and_show_toast`], so a stale "idle" can never hide a new toast.
pub fn hide_toast(app: &AppHandle, last_id: Option<u64>) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(id) = last_id
            && !app2.state::<AppState>().toast_seq.is_latest(id)
        {
            return;
        }
        if let Some(h) = app2.get_webview_window(TOAST).as_ref().and_then(raw_hwnd) {
            window_style::hide(h);
        }
        crate::toast_track::on_hidden(&app2);
    });
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickInputOpenPayload {
    pub native_lang: crate::core::lang::Lang,
    pub target_lang: crate::core::lang::Lang,
    pub cycle: Vec<crate::core::lang::Lang>,
    pub ui_lang: crate::core::settings::UiLang,
    /// Current session id (see `QuickInputSession::session`).
    pub session: u64,
}

pub fn quick_input_payload(app: &AppHandle) -> QuickInputOpenPayload {
    let state = app.state::<AppState>();
    let s = state.settings_snapshot();
    QuickInputOpenPayload {
        native_lang: s.native_lang,
        target_lang: s.target_lang,
        cycle: target_cycle(&s.enabled_target_langs, s.native_lang),
        ui_lang: s.ui_lang,
        session: state.quick_input.guard().session,
    }
}

/// True if `session` is the bar's current session (calls from an older one are ignored).
pub fn is_current_session(app: &AppHandle, session: u64) -> bool {
    app.state::<AppState>().quick_input.guard().session == session
}

/// Hotkey handler: open the bar (or close it if already open).
pub fn toggle_quick_input(app: &AppHandle) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        let state = app2.state::<AppState>();
        if state.quick_input.guard().open {
            dismiss_quick_input(&app2, true, false);
            return;
        }
        let Some(w) = app2.get_webview_window(QUICK_INPUT) else { return };
        let Some(h) = raw_hwnd(&w) else { return };
        let fg = focus::foreground_window();
        {
            let mut qi = state.quick_input.guard();
            qi.open = true;
            qi.session = qi.session.wrapping_add(1);
            qi.prev_foreground = if fg == h { 0 } else { fg };
            qi.game = crate::platform::game::of_window(qi.prev_foreground);
        }
        let (rect, scale) = monitor::monitor_for_window(fg);
        let p = quick_input_placement(rect, scale);
        window_style::show_at_no_activate(h, p.x, p.y, p.w, p.h);
        window_style::show_at_no_activate(h, p.x, p.y, p.w, p.h);
        // No synthetic keystrokes (see `focus::take_foreground`). If Windows still
        // refuses the foreground switch, keystrokes would go to the game: never present
        // the bar as an input session in that state. Close it and say so instead.
        let focused = focus::take_foreground(h);
        if !focused {
            {
                let mut qi = state.quick_input.guard();
                qi.open = false;
                qi.prev_foreground = 0;
                qi.game = None;
            }
            window_style::hide(h);
            let s = state.settings_snapshot();
            crate::toast::show_error(&app2, s.native_lang.badge(), s.target_lang.badge(), "focus_denied", None, "app");
            return;
        }
        // wry: MoveFocus + SetFocus only (no SendInput).
        let _ = AsRef::<tauri::Webview>::as_ref(&w).set_focus();
        let _ = app2.emit_to(QUICK_INPUT, "quick-input:open", quick_input_payload(&app2));
        warm_up_provider(&app2);
    });
}

/// Pre-connect to the active provider while the user is still typing (the
/// bar on open, direct typing at the start of a session).
pub fn warm_up_provider(app: &AppHandle) {
    let state = app.state::<AppState>();
    let Some(kind) = state.settings_snapshot().primary_connection().map(|c| c.kind) else { return };
    if let Some(origin) = crate::providers::http::warm_up_origin(kind.id()) {
        tauri::async_runtime::spawn(crate::providers::http::warm_up(state.http.clone(), origin));
    }
}

/// Hide the bar; optionally restore focus to the saved window and auto-paste.
///
/// Note: `run_on_main_thread` executes synchronously when already on the main
/// thread (hotkeys, window events and sync commands all are), so `open` flips
/// immediately and a fast close/reopen cannot observe a stale state.
pub fn dismiss_quick_input(app: &AppHandle, restore_focus: bool, auto_paste: bool) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        let state = app2.state::<AppState>();
        let prev = {
            let mut qi = state.quick_input.guard();
            if !qi.open {
                return;
            }
            qi.open = false;
            qi.game = None;
            std::mem::take(&mut qi.prev_foreground)
        };
        // Any translation still in flight belongs to a session that is now over:
        // it must not touch the clipboard or the saved draft when it returns.
        state.outbound_seq.next();
        if let Some(h) = app2.get_webview_window(QUICK_INPUT).as_ref().and_then(raw_hwnd) {
            window_style::hide(h);
        }
        let _ = app2.emit_to(QUICK_INPUT, "quick-input:closed", ());
        if restore_focus && focus::restore_foreground(prev) && auto_paste {
            // Opt-in only: wait for the game to regain focus, then Ctrl+V (never Enter),
            // and only if that same window is still in front and the bar is still closed.
            let app3 = app2.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(60));
                let bar_open = app3.state::<AppState>().quick_input.guard().open;
                if !bar_open && focus::foreground_window() == prev {
                    let _ = send_input::paste_ctrl_v();
                }
            });
        }
    });
}

pub fn open_settings(app: &AppHandle) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(w) = app2.get_webview_window(SETTINGS) {
            let _ = w.unminimize();
            let _ = w.show();
            // Not `w.set_focus()`: tao falls back to a synthetic Alt key press
            // (SendInput) when SetForegroundWindow is refused. Plain call only.
            if let Some(h) = raw_hwnd(&w) {
                focus::restore_foreground(h);
            }
            return;
        }
        let ui = app2.state::<AppState>().settings_snapshot().ui_lang;
        let _ = WebviewWindowBuilder::new(&app2, SETTINGS, WebviewUrl::App("settings.html".into()))
            .title(t(ui, "app.name"))
            .inner_size(780.0, 540.0)
            .min_inner_size(720.0, 500.0)
            .resizable(true)
            .center()
            .background_color(tauri::window::Color(15, 17, 23, 255))
            .visible(true)
            .focused(true)
            .build();
    });
}
