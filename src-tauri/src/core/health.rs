//! Service health: turns individual translation outcomes into one status the user
//! can see (tray icon, tooltip, Settings), so the app never stops working silently.
//! Tracked per API connection (failover), so one dead key does not hide a working
//! backup and vice versa. Pure logic: callers pass the clock. Only error codes are
//! kept, never text.

use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Ok,
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HealthStatus {
    pub level: Level,
    /// i18n code under `health.*`; `None` when everything is fine.
    pub code: Option<String>,
    /// e.g. seconds left in a rate-limit cooldown, or a connection's name.
    pub detail: Option<String>,
}

impl HealthStatus {
    pub fn ok() -> Self {
        Self { level: Level::Ok, code: None, detail: None }
    }
    pub fn new(level: Level, code: &str, detail: Option<String>) -> Self {
        Self { level, code: Some(code.into()), detail }
    }
    pub fn is_ok(&self) -> bool {
        self.level == Level::Ok
    }
}

/// Wait used when a provider rate-limits without saying for how long.
pub const DEFAULT_COOLDOWN: Duration = Duration::from_secs(30);
/// After a daily-quota error, don't call again for this long (each call would fail).
pub const QUOTA_COOLDOWN: Duration = Duration::from_secs(300);
/// Average latency (ms) over the recent window that counts as "slow".
pub const SLOW_MS: u32 = 3000;
const LATENCY_WINDOW: usize = 5;
const MIN_SAMPLES: usize = 3;

/// Errors caused by the service or setup. Input-side refusals (too long, sensitive,
/// stale, focus) say nothing about whether the service works and are ignored.
pub fn is_service_error(code: &str) -> bool {
    matches!(
        code,
        "missing_api_key"
            | "invalid_api_key"
            | "secret_store"
            | "quota_exhausted"
            | "rate_limited"
            | "network_error"
            | "timeout"
            | "provider_error"
            | "invalid_config"
    )
}

fn level_of(code: &str) -> Level {
    match code {
        // Nothing will work until the user acts.
        "missing_api_key" | "invalid_api_key" | "secret_store" | "quota_exhausted" | "invalid_config" => Level::Error,
        // May recover by itself.
        _ => Level::Warning,
    }
}

#[derive(Debug, Default)]
struct ConnHealth {
    last_error: Option<(String, Option<String>)>,
    cooldown_until: Option<Instant>,
}

/// What the caller knows about one enabled connection.
#[derive(Debug, Clone)]
pub struct ConnInfo {
    pub id: String,
    /// Shown to the user when this connection is down but a backup works.
    pub label: String,
    pub missing_key: bool,
}

#[derive(Debug, Default)]
pub struct HealthMonitor {
    conns: BTreeMap<String, ConnHealth>,
    latencies_ms: VecDeque<u32>,
    /// Standing setup problems, e.g. `hotkey_in_use`, `clipboard_unavailable`.
    issues: BTreeSet<String>,
}

impl HealthMonitor {
    pub fn record_success(&mut self, conn: &str, latency: Duration) {
        self.conns.remove(conn);
        if self.latencies_ms.len() == LATENCY_WINDOW {
            self.latencies_ms.pop_front();
        }
        self.latencies_ms.push_back(u32::try_from(latency.as_millis()).unwrap_or(u32::MAX));
    }

    /// `detail` for `rate_limited` is the provider's suggested wait in seconds.
    pub fn record_error(&mut self, conn: &str, code: &str, detail: Option<&str>, now: Instant) {
        if !is_service_error(code) {
            return;
        }
        let c = self.conns.entry(conn.to_string()).or_default();
        match code {
            "rate_limited" => {
                let wait = detail.and_then(|d| d.parse::<u64>().ok()).map(Duration::from_secs).unwrap_or(DEFAULT_COOLDOWN);
                c.cooldown_until = Some(now + wait);
            }
            "quota_exhausted" => c.cooldown_until = Some(now + QUOTA_COOLDOWN),
            _ => {}
        }
        // Keep only safe detail codes (never server text: callers pass our own codes).
        c.last_error = Some((code.to_string(), detail.map(str::to_string)));
    }

    /// Whole seconds left before this connection may be called again.
    pub fn cooldown_remaining(&self, conn: &str, now: Instant) -> Option<u64> {
        let until = self.conns.get(conn)?.cooldown_until?;
        let left = until.checked_duration_since(now)?;
        (!left.is_zero()).then(|| left.as_secs_f64().ceil() as u64)
    }

    /// Code of the long-term condition behind an active cooldown.
    pub fn cooldown_reason(&self, conn: &str) -> Option<&str> {
        self.conns
            .get(conn)?
            .last_error
            .as_ref()
            .map(|(c, _)| c.as_str())
            .filter(|c| *c == "rate_limited" || *c == "quota_exhausted")
    }

    /// Longest cooldown among connections (to refresh the screen when it ends).
    pub fn max_cooldown(&self, now: Instant) -> Option<u64> {
        self.conns.keys().filter_map(|id| self.cooldown_remaining(id, now)).max()
    }

    /// Forget one connection's errors (new key, model or endpoint).
    pub fn clear_connection(&mut self, conn: &str) {
        self.conns.remove(conn);
    }

    /// Forget every provider error and cooldown.
    pub fn clear_errors(&mut self) {
        self.conns.clear();
        self.latencies_ms.clear();
    }

    pub fn set_issue(&mut self, code: &str, present: bool) {
        if present {
            self.issues.insert(code.to_string());
        } else {
            self.issues.remove(code);
        }
    }

    pub fn issues(&self) -> impl Iterator<Item = &str> {
        self.issues.iter().map(String::as_str)
    }

    pub fn average_latency_ms(&self) -> Option<u32> {
        if self.latencies_ms.len() < MIN_SAMPLES {
            return None;
        }
        Some(self.latencies_ms.iter().sum::<u32>() / self.latencies_ms.len() as u32)
    }

    /// One connection's own state (Settings shows it next to each connection).
    pub fn connection_status(&self, conn: &str, now: Instant, missing_key: bool) -> HealthStatus {
        if missing_key {
            return HealthStatus::new(Level::Error, "missing_api_key", None);
        }
        let Some((code, detail)) = self.conns.get(conn).and_then(|c| c.last_error.as_ref()) else {
            return HealthStatus::ok();
        };
        match code.as_str() {
            // A rate-limit wait that ran out no longer blocks anything.
            "rate_limited" => match self.cooldown_remaining(conn, now) {
                Some(left) => HealthStatus::new(Level::Warning, code, Some(left.to_string())),
                None => HealthStatus::ok(),
            },
            _ => HealthStatus::new(level_of(code), code, detail.clone()),
        }
    }

    /// Overall status for the enabled connections, in failover order.
    pub fn status(&self, now: Instant, conns: &[ConnInfo]) -> HealthStatus {
        if conns.is_empty() {
            return HealthStatus::new(Level::Error, "no_connection", None);
        }
        let each: Vec<HealthStatus> =
            conns.iter().map(|c| self.connection_status(&c.id, now, c.missing_key)).collect();
        match each.iter().position(HealthStatus::is_ok) {
            // Nothing works: the first connection's problem is the one to fix.
            None => return each[0].clone(),
            Some(_) => {
                if let Some(down) = each.iter().position(|s| !s.is_ok()) {
                    // Still translating through a backup, but say which one is down.
                    return HealthStatus::new(Level::Warning, "connection_down", Some(conns[down].label.clone()));
                }
            }
        }
        if let Some(issue) = self.issues.iter().next() {
            return HealthStatus::new(Level::Warning, issue, None);
        }
        if let Some(avg) = self.average_latency_ms().filter(|ms| *ms >= SLOW_MS) {
            return HealthStatus::new(Level::Warning, "slow", Some(format!("{:.1}", f64::from(avg) / 1000.0)));
        }
        HealthStatus::ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(missing_key: bool) -> Vec<ConnInfo> {
        vec![ConnInfo { id: "a".into(), label: "A".into(), missing_key }]
    }

    fn two() -> Vec<ConnInfo> {
        vec![
            ConnInfo { id: "a".into(), label: "Gemini 1".into(), missing_key: false },
            ConnInfo { id: "b".into(), label: "Gemini 2".into(), missing_key: false },
        ]
    }

    #[test]
    fn healthy_by_default_and_after_success() {
        let mut h = HealthMonitor::default();
        let now = Instant::now();
        assert_eq!(h.status(now, &one(false)), HealthStatus::ok());
        h.record_error("a", "network_error", None, now);
        assert_eq!(h.status(now, &one(false)).level, Level::Warning);
        h.record_success("a", Duration::from_millis(400));
        assert_eq!(h.status(now, &one(false)), HealthStatus::ok());
        assert_eq!(h.status(now, &[]).code.as_deref(), Some("no_connection"));
    }

    #[test]
    fn missing_key_and_bad_key_are_errors() {
        let mut h = HealthMonitor::default();
        let now = Instant::now();
        assert_eq!(h.status(now, &one(true)).code.as_deref(), Some("missing_api_key"));
        h.record_error("a", "invalid_api_key", None, now);
        let s = h.status(now, &one(false));
        assert_eq!((s.level, s.code.as_deref()), (Level::Error, Some("invalid_api_key")));
    }

    #[test]
    fn rate_limit_cooldown_uses_provider_delay_then_expires() {
        let mut h = HealthMonitor::default();
        let now = Instant::now();
        h.record_error("a", "rate_limited", Some("42"), now);
        assert_eq!(h.cooldown_remaining("a", now), Some(42));
        assert_eq!(h.cooldown_remaining("b", now), None, "per connection");
        assert_eq!(h.status(now, &one(false)).detail.as_deref(), Some("42"));
        assert_eq!(h.cooldown_reason("a"), Some("rate_limited"));
        let later = now + Duration::from_secs(43);
        assert_eq!(h.cooldown_remaining("a", later), None);
        assert_eq!(h.status(later, &one(false)), HealthStatus::ok());
        // No delay given: default wait.
        h.record_error("a", "rate_limited", None, now);
        assert_eq!(h.cooldown_remaining("a", now), Some(DEFAULT_COOLDOWN.as_secs()));
        assert_eq!(h.max_cooldown(now), Some(DEFAULT_COOLDOWN.as_secs()));
    }

    #[test]
    fn daily_quota_is_an_error_with_a_long_cooldown() {
        let mut h = HealthMonitor::default();
        let now = Instant::now();
        h.record_error("a", "quota_exhausted", None, now);
        assert_eq!(h.status(now, &one(false)).level, Level::Error);
        assert_eq!(h.cooldown_remaining("a", now), Some(QUOTA_COOLDOWN.as_secs()));
        h.clear_connection("a");
        assert_eq!(h.status(now, &one(false)), HealthStatus::ok());
    }

    #[test]
    fn a_working_backup_turns_errors_into_a_named_warning() {
        let mut h = HealthMonitor::default();
        let now = Instant::now();
        h.record_error("a", "quota_exhausted", None, now);
        let s = h.status(now, &two());
        assert_eq!((s.level, s.code.as_deref(), s.detail.as_deref()), (Level::Warning, Some("connection_down"), Some("Gemini 1")));
        // Both down: the first connection's error is shown.
        h.record_error("b", "invalid_api_key", None, now);
        assert_eq!(h.status(now, &two()).code.as_deref(), Some("quota_exhausted"));
    }

    #[test]
    fn input_refusals_do_not_change_health() {
        let mut h = HealthMonitor::default();
        let now = Instant::now();
        for code in ["text_too_long", "sensitive_blocked", "stale", "focus_denied", "empty"] {
            h.record_error("a", code, None, now);
        }
        assert_eq!(h.status(now, &one(false)), HealthStatus::ok());
    }

    #[test]
    fn standing_issues_and_slowness_are_warnings() {
        let mut h = HealthMonitor::default();
        let now = Instant::now();
        h.set_issue("hotkey_in_use", true);
        assert_eq!(h.status(now, &one(false)).code.as_deref(), Some("hotkey_in_use"));
        h.set_issue("hotkey_in_use", false);
        for _ in 0..3 {
            h.record_success("a", Duration::from_millis(4200));
        }
        let s = h.status(now, &one(false));
        assert_eq!((s.code.as_deref(), s.detail.as_deref()), (Some("slow"), Some("4.2")));
        for _ in 0..5 {
            h.record_success("a", Duration::from_millis(500));
        }
        assert_eq!(h.status(now, &one(false)), HealthStatus::ok());
    }
}
