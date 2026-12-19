//! Service health: turns individual translation outcomes into one status the user
//! can see (tray icon, tooltip, Settings), so the app never stops working silently.
//! Pure logic: callers pass the clock. Only error codes are kept, never text.

use serde::Serialize;
use std::collections::{BTreeSet, VecDeque};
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
    /// e.g. seconds left in a rate-limit cooldown.
    pub detail: Option<String>,
}

impl HealthStatus {
    pub fn ok() -> Self {
        Self { level: Level::Ok, code: None, detail: None }
    }
    fn new(level: Level, code: &str, detail: Option<String>) -> Self {
        Self { level, code: Some(code.into()), detail }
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
fn is_service_error(code: &str) -> bool {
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
pub struct HealthMonitor {
    last_error: Option<(String, Option<String>)>,
    cooldown_until: Option<Instant>,
    latencies_ms: VecDeque<u32>,
    /// Standing setup problems, e.g. `hotkey_in_use`, `clipboard_unavailable`.
    issues: BTreeSet<String>,
}

impl HealthMonitor {
    pub fn record_success(&mut self, latency: Duration) {
        self.last_error = None;
        self.cooldown_until = None;
        if self.latencies_ms.len() == LATENCY_WINDOW {
            self.latencies_ms.pop_front();
        }
        self.latencies_ms.push_back(u32::try_from(latency.as_millis()).unwrap_or(u32::MAX));
    }

    /// `detail` for `rate_limited` is the provider's suggested wait in seconds.
    pub fn record_error(&mut self, code: &str, detail: Option<&str>, now: Instant) {
        if !is_service_error(code) {
            return;
        }
        match code {
            "rate_limited" => {
                let wait = detail.and_then(|d| d.parse::<u64>().ok()).map(Duration::from_secs).unwrap_or(DEFAULT_COOLDOWN);
                self.cooldown_until = Some(now + wait);
            }
            "quota_exhausted" => self.cooldown_until = Some(now + QUOTA_COOLDOWN),
            _ => {}
        }
        // Keep only safe detail codes (never server text: callers pass our own codes).
        self.last_error = Some((code.to_string(), detail.map(str::to_string)));
    }

    /// Whole seconds left before the provider may be called again.
    pub fn cooldown_remaining(&self, now: Instant) -> Option<u64> {
        let until = self.cooldown_until?;
        let left = until.checked_duration_since(now)?;
        (!left.is_zero()).then(|| left.as_secs_f64().ceil() as u64)
    }

    /// Code of the long-term condition behind an active cooldown.
    pub fn cooldown_reason(&self) -> Option<&str> {
        self.last_error.as_ref().map(|(c, _)| c.as_str()).filter(|c| *c == "rate_limited" || *c == "quota_exhausted")
    }

    /// Forget provider errors and cooldowns (new key, other provider or model).
    pub fn clear_errors(&mut self) {
        self.last_error = None;
        self.cooldown_until = None;
        self.latencies_ms.clear();
    }

    pub fn set_issue(&mut self, code: &str, present: bool) {
        if present {
            self.issues.insert(code.to_string());
        } else {
            self.issues.remove(code);
        }
    }

    pub fn average_latency_ms(&self) -> Option<u32> {
        if self.latencies_ms.len() < MIN_SAMPLES {
            return None;
        }
        Some(self.latencies_ms.iter().sum::<u32>() / self.latencies_ms.len() as u32)
    }

    /// Worst current condition. `missing_key` is known from the key store.
    pub fn status(&self, now: Instant, missing_key: bool) -> HealthStatus {
        if missing_key {
            return HealthStatus::new(Level::Error, "missing_api_key", None);
        }
        if let Some((code, detail)) = &self.last_error {
            match code.as_str() {
                // A cooldown that ran out no longer blocks anything.
                "rate_limited" => {
                    if let Some(left) = self.cooldown_remaining(now) {
                        return HealthStatus::new(Level::Warning, code, Some(left.to_string()));
                    }
                }
                _ => return HealthStatus::new(level_of(code), code, detail.clone()),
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

    #[test]
    fn healthy_by_default_and_after_success() {
        let mut h = HealthMonitor::default();
        let now = Instant::now();
        assert_eq!(h.status(now, false), HealthStatus::ok());
        h.record_error("network_error", None, now);
        assert_eq!(h.status(now, false).level, Level::Warning);
        h.record_success(Duration::from_millis(400));
        assert_eq!(h.status(now, false), HealthStatus::ok());
    }

    #[test]
    fn missing_key_and_bad_key_are_errors() {
        let mut h = HealthMonitor::default();
        let now = Instant::now();
        assert_eq!(h.status(now, true).code.as_deref(), Some("missing_api_key"));
        h.record_error("invalid_api_key", None, now);
        let s = h.status(now, false);
        assert_eq!((s.level, s.code.as_deref()), (Level::Error, Some("invalid_api_key")));
    }

    #[test]
    fn rate_limit_cooldown_uses_provider_delay_then_expires() {
        let mut h = HealthMonitor::default();
        let now = Instant::now();
        h.record_error("rate_limited", Some("42"), now);
        assert_eq!(h.cooldown_remaining(now), Some(42));
        assert_eq!(h.status(now, false).detail.as_deref(), Some("42"));
        assert_eq!(h.cooldown_reason(), Some("rate_limited"));
        let later = now + Duration::from_secs(43);
        assert_eq!(h.cooldown_remaining(later), None);
        assert_eq!(h.status(later, false), HealthStatus::ok());
        // No delay given: default wait.
        h.record_error("rate_limited", None, now);
        assert_eq!(h.cooldown_remaining(now), Some(DEFAULT_COOLDOWN.as_secs()));
    }

    #[test]
    fn daily_quota_is_an_error_with_a_long_cooldown() {
        let mut h = HealthMonitor::default();
        let now = Instant::now();
        h.record_error("quota_exhausted", None, now);
        assert_eq!(h.status(now, false).level, Level::Error);
        assert_eq!(h.cooldown_remaining(now), Some(QUOTA_COOLDOWN.as_secs()));
    }

    #[test]
    fn input_refusals_do_not_change_health() {
        let mut h = HealthMonitor::default();
        let now = Instant::now();
        for code in ["text_too_long", "sensitive_blocked", "stale", "focus_denied", "empty"] {
            h.record_error(code, None, now);
        }
        assert_eq!(h.status(now, false), HealthStatus::ok());
    }

    #[test]
    fn standing_issues_and_slowness_are_warnings() {
        let mut h = HealthMonitor::default();
        let now = Instant::now();
        h.set_issue("hotkey_in_use", true);
        assert_eq!(h.status(now, false).code.as_deref(), Some("hotkey_in_use"));
        h.set_issue("hotkey_in_use", false);
        for _ in 0..3 {
            h.record_success(Duration::from_millis(4200));
        }
        let s = h.status(now, false);
        assert_eq!((s.code.as_deref(), s.detail.as_deref()), (Some("slow"), Some("4.2")));
        for _ in 0..5 {
            h.record_success(Duration::from_millis(500));
        }
        assert_eq!(h.status(now, false), HealthStatus::ok());
    }
}
