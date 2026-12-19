//! App glue for `core::health`: records every provider outcome per connection,
//! refuses calls to a connection during its rate-limit cooldown, and republishes
//! the status (tray + Settings) whenever it changes.

use crate::app_state::{AppState, LockExt};
use crate::core::health::{ConnInfo, HealthStatus, Level};
use crate::core::settings::Connection;
use crate::providers::TranslationError;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

/// Shown when a connection has no name of its own.
pub fn display_name(c: &Connection, index: usize) -> String {
    if c.label.trim().is_empty() { format!("#{} {}", index + 1, c.kind.id()) } else { c.label.clone() }
}

fn conn_infos(state: &AppState) -> Vec<ConnInfo> {
    let s = state.settings_snapshot();
    let present = state.secrets.present_ids().ok();
    s.connections
        .iter()
        .enumerate()
        .filter(|(_, c)| c.enabled)
        .map(|(i, c)| ConnInfo {
            id: c.id.clone(),
            label: display_name(c, i),
            missing_key: c.needs_key() && !present.as_ref().is_some_and(|p| p.contains(&c.id)),
        })
        .collect()
}

/// Overall status over the enabled connections, plus a "running low" warning for
/// the connection that is used first.
pub fn status(app: &AppHandle) -> HealthStatus {
    let state = app.state::<AppState>();
    let infos = conn_infos(&state);
    let s = state.health.guard().status(Instant::now(), &infos);
    if s.level != Level::Ok {
        return s;
    }
    match crate::usage::primary_left_if_low(app) {
        Some(left) => HealthStatus::new(Level::Warning, "quota_low", Some(left.to_string())),
        None => s,
    }
}

/// One connection's own status (shown next to it in Settings).
pub fn connection_status(app: &AppHandle, c: &Connection, missing_key: bool) -> HealthStatus {
    app.state::<AppState>().health.guard().connection_status(&c.id, Instant::now(), missing_key)
}

/// During a cooldown, answer at once without touching the network: every call
/// would fail anyway and only push the provider's limit further out.
pub fn check_cooldown(app: &AppHandle, conn: &str) -> Result<(), TranslationError> {
    let state = app.state::<AppState>();
    let h = state.health.guard();
    match h.cooldown_remaining(conn, Instant::now()) {
        None => Ok(()),
        Some(left) => Err(match h.cooldown_reason(conn) {
            Some("quota_exhausted") => TranslationError::QuotaExhausted,
            _ => TranslationError::RateLimited(Some(left.to_string())),
        }),
    }
}

/// Record one provider call on a connection: `Ok(latency)` or the error it returned.
pub fn record(app: &AppHandle, conn: &str, outcome: Result<Duration, &TranslationError>) {
    let before = status(app);
    let cooldown = {
        let state = app.state::<AppState>();
        let mut h = state.health.guard();
        match outcome {
            Ok(latency) => h.record_success(conn, latency),
            Err(e) => h.record_error(conn, e.code(), e.detail(), Instant::now()),
        }
        h.max_cooldown(Instant::now())
    };
    publish_if_changed(app, &before);
    // Clear the "wait N seconds" state on screen once the wait is over.
    if let Some(secs) = cooldown.filter(|_| outcome.is_err()) {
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

pub fn publish_if_changed(app: &AppHandle, before: &HealthStatus) {
    if &status(app) != before {
        publish(app);
    }
}

pub fn publish(app: &AppHandle) {
    crate::tray::refresh(app);
    crate::commands::notify_settings_changed(app);
}
