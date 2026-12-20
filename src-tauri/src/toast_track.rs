//! Read popup behaviour around the mouse, while it is visible:
//! - Follow mode: the popup sits next to the cursor and moves with it.
//! - Anchored mode: with the cursor over a card, the card stops (timer paused),
//!   shows all its text and takes the mouse wheel to scroll. The window still
//!   never takes keyboard focus (NOACTIVATE); it is click-through again as soon
//!   as the cursor leaves the card.
//! - Pin hotkey: the card stays until pressed again (and stops following).
//!
//! The cursor is read with `GetCursorPos` every 16 ms, only while the popup is
//! on screen. No hooks, nothing read from other apps.

use crate::app_state::{AppState, LockExt};
use crate::core::placement::Rect;
use crate::core::settings::ToastMotion;
use crate::core::toast_track::{follow_origin, hit};
use crate::platform::{cursor, monitor, window_style};
use crate::windows::TOAST;
use serde::Deserialize;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// CSS padding around the cards inside the popup window (`.toast-root`).
pub const ROOT_INSET_CSS: f64 = 8.0;

/// A card's box inside the popup window, in CSS px (from the toast webview).
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct CardBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Default)]
pub struct TrackState {
    pub visible: bool,
    /// Popup window position (physical px) and DPI scale.
    pub origin: (i32, i32),
    pub scale: f64,
    pub cards: Vec<CardBox>,
    pub pinned: bool,
    pub hovering: bool,
    pub hwnd: isize,
    last_cursor: (i32, i32),
}

impl TrackState {
    fn card_rects(&self) -> Vec<Rect> {
        let s = if self.scale > 0.0 { self.scale } else { 1.0 };
        self.cards
            .iter()
            .map(|c| Rect {
                x: self.origin.0 + (c.x * s).round() as i32,
                y: self.origin.1 + (c.y * s).round() as i32,
                w: (c.w * s).round() as i32,
                h: (c.h * s).round() as i32,
            })
            .collect()
    }
}

/// The popup was just placed and shown.
pub fn on_shown(app: &AppHandle, hwnd: isize, origin: (i32, i32), scale: f64) {
    let state = app.state::<AppState>();
    let mut t = state.toast_track.guard();
    t.visible = true;
    t.hwnd = hwnd;
    t.origin = origin;
    t.scale = scale;
}

/// The popup was hidden: forget cards, drop pin and hover, click-through again.
pub fn on_hidden(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut t = state.toast_track.guard();
    if t.hovering && t.hwnd != 0 {
        window_style::set_click_through(t.hwnd, true);
    }
    *t = TrackState { hwnd: t.hwnd, ..Default::default() };
}

/// The toast webview reports where its cards are and whether one is pinned.
pub fn on_layout(app: &AppHandle, cards: Vec<CardBox>, pinned: bool) {
    let state = app.state::<AppState>();
    let mut t = state.toast_track.guard();
    t.cards = cards.into_iter().take(4).filter(|c| c.w.is_finite() && c.h.is_finite()).collect();
    t.pinned = pinned;
}

/// Pin hotkey: ask the popup to pin or unpin its newest card.
pub fn toggle_pin(app: &AppHandle) {
    let visible = app.state::<AppState>().toast_track.guard().visible;
    if visible {
        let _ = app.emit_to(TOAST, "toast:pin", ());
    }
}

/// Where a follow-mode popup goes for the cursor at `at` (physical px).
pub fn follow_target(at: (i32, i32), card: Option<(i32, i32)>, scale: f64, win_w: i32) -> (i32, i32) {
    let (work, mon_scale) = monitor::monitor_for_point(at.0, at.1);
    let scale = if scale > 0.0 { scale } else { mon_scale };
    let inset = (ROOT_INSET_CSS * scale).round() as i32;
    let (cw, ch) = card.unwrap_or((win_w - 2 * inset, (96.0 * scale) as i32));
    follow_origin(at, cw, ch, inset, work, scale)
}

/// Background loop: cheap when the popup is hidden (one check every 150 ms).
pub fn start(app: &AppHandle) {
    let app = app.clone();
    std::thread::Builder::new()
        .name("toast-track".into())
        .spawn(move || {
            loop {
                let visible = app.state::<AppState>().toast_track.guard().visible;
                std::thread::sleep(Duration::from_millis(if visible { 16 } else { 150 }));
                if visible {
                    tick(&app);
                }
            }
        })
        .ok();
}

fn tick(app: &AppHandle) {
    let Some(at) = cursor::position() else { return };
    let state = app.state::<AppState>();
    let motion = state.settings_snapshot().toast_motion;
    let mut t = state.toast_track.guard();
    if !t.visible || t.hwnd == 0 {
        return;
    }
    let hwnd = t.hwnd;
    if motion == ToastMotion::Follow && !t.pinned {
        if at == t.last_cursor {
            return;
        }
        t.last_cursor = at;
        let s = if t.scale > 0.0 { t.scale } else { 1.0 };
        let card = t.cards.first().map(|c| ((c.w * s).round() as i32, (c.h * s).round() as i32));
        let target = follow_target(at, card, t.scale, 0);
        if target != t.origin {
            t.origin = target;
            drop(t);
            let _ = app.run_on_main_thread(move || window_style::move_no_activate(hwnd, target.0, target.1));
        }
        return;
    }
    // Anchored (or pinned): the cursor over a card holds it and lets the wheel scroll it.
    let over = t.card_rects().iter().any(|r| hit(r, at.0, at.1));
    if over != t.hovering {
        t.hovering = over;
        drop(t);
        let _ = app.run_on_main_thread(move || window_style::set_click_through(hwnd, !over));
        let _ = app.emit_to(TOAST, "toast:hover", over);
    }
}
