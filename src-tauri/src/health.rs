//! App glue for `core::health`: records every provider outcome, refuses calls
//! during a rate-limit cooldown, and republishes the status (tray + Settings)
//! whenever it changes.

use crate::app_state::{AppState, LockExt};
use crate::core::health::HealthStatus;
use crate::providers::TranslationError;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

/// Current status, including "no key stored for the active provider".
pub fn status(app: &AppHandle) -> HealthStatus {
    let state = app.state::<AppState>();
    let kind = state.settings_snapshot().active_provider;
    let missing_key = kind.needs_key() && !state.secrets.has(kind.id());
    state.health.guard().status(Instant::now(), missing_key)
}

/// During a cooldown, answer at once without touching the network: every call
/// would fail anyway and only push the provider's limit further out.
pub fn check_cooldown(app: &AppHandle) -> Result<(), TranslationError> {
    let state = app.state::<AppState>();
    let h = state.health.guard();
    match h.cooldown_remaining(Instant::now()) {
        None => Ok(()),
        Some(left) => Err(match h.cooldown_reason() {
            Some("quota_exhausted") => TranslationError::QuotaExhausted,
            _ => TranslationError::RateLimited(Some(left.to_string())),
        }),
    }
}

/// Record one provider call: `Ok(latency)` or the error it returned.
pub fn record(app: &AppHandle, outcome: Result<Duration, &TranslationError>) {
    let before = status(app);
    let cooldown = {
        let state = app.state::<AppState>();
        let mut h = state.health.guard();
        match outcome {
            Ok(latency) => h.record_success(latency),
            Err(e) => h.record_error(e.code(), e.detail(), Instant::now()),
        }
        h.cooldown_remaining(Instant::now())
    };
    publish_if_changed(app, &before);
    // Clear the "wait N seconds" state on screen once the wait is over.
    if let Some(secs) = cooldown {
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(secs) + Duration::from_millis(200));
            publish(&app);
        });
    }
}

/// Standing setup problems (`hotkey_in_use`, `clipboard_unavailable`).
pub fn set_issue(app: &AppHandle, code: &str, present: bool) {
    let before = status(app);
    app.state::<AppState>().health.guard().set_issue(code, present);
    publish_if_changed(app, &before);
}

fn publish_if_changed(app: &AppHandle, before: &HealthStatus) {
    if &status(app) != before {
        publish(app);
    }
}

fn publish(app: &AppHandle) {
    crate::tray::refresh(app);
    crate::commands::notify_settings_changed(app);
}
