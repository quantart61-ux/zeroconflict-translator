//! Toast payloads sent to the toast window (rendered there as plain text only).

use crate::app_state::AppState;
use crate::core::placement::toast_duration_ms;
use crate::core::settings::UiLang;
use crate::windows::{TOAST, place_and_show_toast};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

// `id` is a strictly increasing sequence number: the toast window reports the
// highest one it has seen when it becomes idle (see `windows::hide_toast`).

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ToastKind {
    Translation,
    /// A message the user just copied for sending, with its back-translation.
    Sent,
    Error,
    Preview,
    /// A double copy is being translated. Shown as a small mark on the visible
    /// card, or as a "translating" card when nothing is on screen.
    Pending,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToastPayload {
    pub id: u64,
    pub kind: ToastKind,
    pub source_badge: String,
    pub target_badge: String,
    pub text: String,
    /// `Sent`: the message translated back into the user's language.
    pub subtext: Option<String>,
    pub provider: String,
    pub error_code: Option<String>,
    pub error_detail: Option<String>,
    pub duration_ms: u64,
    /// A newer copy is still being translated (small mark on this card).
    pub busy: bool,
    pub font_size: u32,
    pub opacity: f64,
    pub corner: crate::core::placement::ToastCorner,
    /// The popup follows the cursor (cards sit at its top-left).
    pub follow: bool,
    pub ui_lang: UiLang,
}

fn emit(app: &AppHandle, mut payload: ToastPayload) {
    let state = app.state::<AppState>();
    let s = state.settings_snapshot();
    payload.id = state.toast_seq.next();
    payload.font_size = s.toast_font_size;
    payload.opacity = s.toast_opacity;
    payload.corner = s.toast_custom.map_or(s.toast_corner, |p| p.corner());
    payload.ui_lang = s.ui_lang;
    payload.follow = s.toast_motion == crate::core::settings::ToastMotion::Follow;
    place_and_show_toast(app, payload);
}

/// Drop every visible toast (e.g. after "Clear RAM data").
pub fn clear_all(app: &AppHandle) {
    let _ = app.emit_to(TOAST, "toast:clear", ());
    crate::windows::hide_toast(app, None);
}

fn base(kind: ToastKind, source_badge: &str, target_badge: &str, text: String, provider: &str) -> ToastPayload {
    ToastPayload {
        id: 0,
        kind,
        source_badge: source_badge.into(),
        target_badge: target_badge.into(),
        duration_ms: toast_duration_ms(&text),
        text,
        subtext: None,
        provider: provider.into(),
        error_code: None,
        error_detail: None,
        busy: false,
        font_size: 15,
        opacity: 0.88,
        corner: Default::default(),
        follow: false,
        ui_lang: UiLang::Vi,
    }
}

pub fn show_translation(app: &AppHandle, source_badge: &str, target_badge: &str, text: &str, provider: &str, busy: bool) {
    let mut p = base(ToastKind::Translation, source_badge, target_badge, text.to_string(), provider);
    p.busy = busy;
    emit(app, p);
}

/// A double copy was registered; its translation is on the way.
pub fn show_pending(app: &AppHandle, source_badge: &str, target_badge: &str) {
    let mut p = base(ToastKind::Pending, source_badge, target_badge, String::new(), "");
    p.duration_ms = crate::providers::DEFAULT_TIMEOUT_MS + 1000;
    emit(app, p);
}

/// The last pending copy turned out to need no translation (already in the
/// user's language): drop the "translating" mark or card.
pub fn clear_pending(app: &AppHandle) {
    let _ = app.emit_to(TOAST, "toast:clear-pending", ());
}

/// "Copied: <translation>" plus what it says in the user's language.
pub fn show_sent(app: &AppHandle, native_badge: &str, target_badge: &str, text: &str, back: Option<&str>) {
    let mut p = base(ToastKind::Sent, native_badge, target_badge, text.to_string(), "");
    p.duration_ms = toast_duration_ms(&format!("{text}{}", back.unwrap_or_default()));
    p.subtext = back.map(str::to_string);
    emit(app, p);
}

pub fn show_error(app: &AppHandle, source_badge: &str, target_badge: &str, code: &str, detail: Option<&str>, provider: &str) {
    let mut p = base(ToastKind::Error, source_badge, target_badge, String::new(), provider);
    p.error_code = Some(code.into());
    p.error_detail = detail.map(str::to_string);
    p.duration_ms = 5000;
    emit(app, p);
}

pub fn show_preview(app: &AppHandle) {
    let s = app.state::<AppState>().settings_snapshot();
    let text = crate::i18n::t(s.ui_lang, "toast.preview");
    emit(app, base(ToastKind::Preview, s.target_lang.badge(), s.native_lang.badge(), text, "preview"));
}
