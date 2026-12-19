//! App glue for `core::usage`: counts requests per connection and per quota day so
//! users can see how much of their key is left today and when it refills.
//! Only counts are stored (`usage.json`), never text or keys.

use crate::app_state::{AppState, LockExt};
use crate::core::settings::Connection;
use crate::core::usage::{is_low, next_reset, remaining};
use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

fn now_utc() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn save(state: &AppState) {
    let snapshot = state.usage.guard().clone();
    // Best effort: losing a count is harmless, the provider stays the authority.
    let _ = state.usage_store.save(&snapshot);
}

/// One successful request on `conn`.
pub fn record_success(app: &AppHandle, conn: &str) {
    let state = app.state::<AppState>();
    state.usage.guard().record(conn, now_utc());
    save(&state);
}

/// The provider said the daily quota is gone: show the counter as full.
pub fn mark_exhausted(app: &AppHandle, c: &Connection) {
    let state = app.state::<AppState>();
    state.usage.guard().mark_exhausted(&c.id, c.daily_limit, now_utc());
    save(&state);
}

/// A new key starts with an untouched quota.
pub fn reset(app: &AppHandle, conn: &str) {
    let state = app.state::<AppState>();
    state.usage.guard().reset(conn);
    save(&state);
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageView {
    pub used: u32,
    /// `None` when no daily limit is set (paid key, local gateway).
    pub remaining: Option<u32>,
    pub limit: u32,
    /// Next quota refill (Pacific midnight), UTC milliseconds.
    pub resets_at_ms: i64,
}

pub fn view(app: &AppHandle, c: &Connection) -> UsageView {
    let now = now_utc();
    let used = app.state::<AppState>().usage.guard().used(&c.id, now);
    UsageView { used, remaining: remaining(used, c.daily_limit), limit: c.daily_limit, resets_at_ms: next_reset(now) * 1000 }
}

/// Next daily quota refill, UTC milliseconds.
pub fn next_reset_ms() -> i64 {
    next_reset(now_utc()) * 1000
}

/// Lines left today on the connection tried first, when that is running low.
pub fn primary_left_if_low(app: &AppHandle) -> Option<u32> {
    let state = app.state::<AppState>();
    let s = state.settings_snapshot();
    let c = s.primary_connection()?;
    let used = state.usage.guard().used(&c.id, now_utc());
    is_low(used, c.daily_limit).then(|| remaining(used, c.daily_limit)).flatten()
}
