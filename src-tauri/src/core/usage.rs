//! Daily usage counter, so users can see how long their key lasts.
//!
//! Gemini's per-day quotas reset at midnight US Pacific time, so the "day" is the
//! Pacific calendar date. Only counts are stored (no text, no keys). Pure logic:
//! callers pass the current UTC time in seconds.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const DAY: i64 = 86_400;
const HOUR: i64 = 3_600;

/// Days since 1970-01-01 -> (year, month, day). Howard Hinnant's civil_from_days.
pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { era * 400 + yoe + 1 } else { era * 400 + yoe }, m, d)
}

/// (year, month, day) -> days since 1970-01-01.
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let m = i64::from(m);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Day-of-month of the n-th Sunday (n >= 1) of a month.
fn nth_sunday(y: i64, m: u32, n: u32) -> u32 {
    // 1970-01-01 was a Thursday: weekday 0 = Sunday => (days + 4) mod 7.
    let first = days_from_civil(y, m, 1);
    let wd = (first + 4).rem_euclid(7) as u32;
    1 + (7 - wd) % 7 + 7 * (n - 1)
}

/// UTC offset of US Pacific time at `utc` (PDT -7 h from the second Sunday of March
/// 02:00 PST to the first Sunday of November 02:00 PDT, else PST -8 h).
pub fn pacific_offset(utc: i64) -> i64 {
    let (y, _, _) = civil_from_days((utc - 8 * HOUR).div_euclid(DAY));
    let start = days_from_civil(y, 3, nth_sunday(y, 3, 2)) * DAY + 10 * HOUR; // 02:00 PST
    let end = days_from_civil(y, 11, nth_sunday(y, 11, 1)) * DAY + 9 * HOUR; // 02:00 PDT
    if (start..end).contains(&utc) { -7 * HOUR } else { -8 * HOUR }
}

/// Quota day as "YYYY-MM-DD" in Pacific time.
pub fn quota_day(utc: i64) -> String {
    let (y, m, d) = civil_from_days((utc + pacific_offset(utc)).div_euclid(DAY));
    format!("{y:04}-{m:02}-{d:02}")
}

/// Next Pacific midnight (UTC seconds), when daily quotas refill.
pub fn next_reset(utc: i64) -> i64 {
    let local_day = (utc + pacific_offset(utc)).div_euclid(DAY);
    let midnight_local = (local_day + 1) * DAY;
    // The offset at the moment of midnight (DST never switches at midnight).
    let guess = midnight_local + 8 * HOUR;
    midnight_local - pacific_offset(guess)
}

/// Requests made today per provider id.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UsageCounter {
    pub day: String,
    pub counts: BTreeMap<String, u32>,
}

impl UsageCounter {
    /// Start a fresh day when the quota day changed.
    fn roll(&mut self, utc: i64) {
        let today = quota_day(utc);
        if self.day != today {
            self.day = today;
            self.counts.clear();
        }
    }

    pub fn record(&mut self, provider: &str, utc: i64) {
        self.roll(utc);
        let c = self.counts.entry(provider.to_string()).or_insert(0);
        *c = c.saturating_add(1);
    }

    pub fn used(&self, provider: &str, utc: i64) -> u32 {
        if self.day != quota_day(utc) {
            return 0;
        }
        self.counts.get(provider).copied().unwrap_or(0)
    }

    /// New key: its quota is untouched.
    pub fn reset(&mut self, provider: &str) {
        self.counts.remove(provider);
    }

    /// The provider says the daily quota is gone: show the counter as full.
    pub fn mark_exhausted(&mut self, provider: &str, limit: u32, utc: i64) {
        self.roll(utc);
        let c = self.counts.entry(provider.to_string()).or_insert(0);
        *c = (*c).max(limit);
    }
}

/// Lines left today, if a limit is known (`limit == 0` means none/paid).
pub fn remaining(used: u32, limit: u32) -> Option<u32> {
    (limit > 0).then(|| limit.saturating_sub(used))
}

/// "Running low": at most 10 % (and at least 1) left of a known limit.
pub fn is_low(used: u32, limit: u32) -> bool {
    remaining(used, limit).is_some_and(|r| r > 0 && u64::from(r) * 10 <= u64::from(limit))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc(y: i64, m: u32, d: u32, h: i64, min: i64) -> i64 {
        days_from_civil(y, m, d) * DAY + h * HOUR + min * 60
    }

    #[test]
    fn calendar_roundtrip() {
        for days in [-1000, 0, 1, 59, 365, 10_957, 20_807, 30_000] {
            let (y, m, d) = civil_from_days(days);
            assert_eq!(days_from_civil(y, m, d), days);
        }
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(nth_sunday(2026, 3, 2), 8);
        assert_eq!(nth_sunday(2026, 11, 1), 1);
    }

    #[test]
    fn pacific_daylight_saving() {
        assert_eq!(pacific_offset(utc(2026, 12, 20, 12, 0)), -8 * HOUR);
        assert_eq!(pacific_offset(utc(2026, 7, 1, 12, 0)), -7 * HOUR);
        // 2026-03-08 02:00 PST = 10:00 UTC switches to PDT.
        assert_eq!(pacific_offset(utc(2026, 3, 8, 9, 59)), -8 * HOUR);
        assert_eq!(pacific_offset(utc(2026, 3, 8, 10, 0)), -7 * HOUR);
        // 2026-11-01 02:00 PDT = 09:00 UTC switches back.
        assert_eq!(pacific_offset(utc(2026, 11, 1, 8, 59)), -7 * HOUR);
        assert_eq!(pacific_offset(utc(2026, 11, 1, 9, 0)), -8 * HOUR);
    }

    #[test]
    fn quota_day_and_reset_follow_pacific_midnight() {
        // Winter: midnight PST = 08:00 UTC (15:00 in Vietnam).
        assert_eq!(quota_day(utc(2026, 12, 20, 7, 59)), "2026-12-19");
        assert_eq!(quota_day(utc(2026, 12, 20, 8, 0)), "2026-12-20");
        assert_eq!(next_reset(utc(2026, 12, 20, 7, 0)), utc(2026, 12, 20, 8, 0));
        assert_eq!(next_reset(utc(2026, 12, 20, 9, 0)), utc(2026, 12, 21, 8, 0));
        // Summer: midnight PDT = 07:00 UTC.
        assert_eq!(next_reset(utc(2026, 7, 1, 12, 0)), utc(2026, 7, 2, 7, 0));
    }

    #[test]
    fn counter_rolls_over_and_resets() {
        let mut u = UsageCounter::default();
        let t = utc(2026, 12, 20, 9, 0);
        u.record("gemini", t);
        u.record("gemini", t);
        u.record("deepl", t);
        assert_eq!(u.used("gemini", t), 2);
        // Next quota day: back to zero without any write.
        assert_eq!(u.used("gemini", utc(2026, 12, 21, 9, 0)), 0);
        u.record("gemini", utc(2026, 12, 21, 9, 0));
        assert_eq!(u.used("gemini", utc(2026, 12, 21, 9, 0)), 1);
        assert_eq!(u.used("deepl", utc(2026, 12, 21, 9, 0)), 0);
        u.reset("gemini");
        assert_eq!(u.used("gemini", utc(2026, 12, 21, 9, 0)), 0);
        u.mark_exhausted("gemini", 500, utc(2026, 12, 21, 9, 0));
        assert_eq!(u.used("gemini", utc(2026, 12, 21, 9, 0)), 500);
    }

    #[test]
    fn remaining_and_low() {
        assert_eq!(remaining(120, 500), Some(380));
        assert_eq!(remaining(600, 500), Some(0));
        assert_eq!(remaining(5, 0), None);
        assert!(!is_low(400, 500));
        assert!(is_low(450, 500));
        assert!(!is_low(500, 500), "empty is 'exhausted', not 'low'");
        assert!(!is_low(10, 0));
    }
}
