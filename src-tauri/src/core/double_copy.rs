//! Double-Copy trigger: two clipboard updates with the same content inside a short window.
//!
//! Works purely on OS clipboard-update events; no keyboard hooks.

use super::anti_loop::TextHash;
use std::time::{Duration, Instant};

pub const DEFAULT_WINDOW: Duration = Duration::from_millis(500);
/// Some apps publish several formats in one copy and fire 2 updates within a few ms.
/// A human double `Ctrl+C` is never this fast, so such bursts count as one copy.
pub const MIN_HUMAN_GAP: Duration = Duration::from_millis(40);

#[derive(Debug)]
pub struct DoubleCopyDetector {
    window: Duration,
    last: Option<(TextHash, Instant)>,
}

impl DoubleCopyDetector {
    pub fn new(window: Duration) -> Self {
        Self { window, last: None }
    }

    pub fn set_window(&mut self, window: Duration) {
        self.window = window;
    }

    /// Feed one clipboard update. Returns `true` when it completes a double copy.
    pub fn on_update(&mut self, hash: TextHash, now: Instant) -> bool {
        match self.last {
            Some((prev_hash, prev_at)) if prev_hash == hash => {
                let gap = now.saturating_duration_since(prev_at);
                if gap < MIN_HUMAN_GAP {
                    // Same copy operation; keep the original timestamp.
                    return false;
                }
                if gap <= self.window {
                    self.last = None; // a third copy starts a new pair
                    return true;
                }
                self.last = Some((hash, now));
                false
            }
            _ => {
                self.last = Some((hash, now));
                false
            }
        }
    }

    /// Single-copy mode: `true` when this update should be translated.
    /// The second update of a burst (an app publishing its formats twice
    /// within a few ms, e.g. `OleFlushClipboard`) is the same copy: without
    /// this it was translated twice, a second API call for every copy.
    pub fn on_single(&mut self, hash: TextHash, now: Instant) -> bool {
        if let Some((prev_hash, prev_at)) = self.last
            && prev_hash == hash
            && now.saturating_duration_since(prev_at) < MIN_HUMAN_GAP
        {
            return false;
        }
        self.last = Some((hash, now));
        true
    }

    pub fn reset(&mut self) {
        self.last = None;
    }
}

impl Default for DoubleCopyDetector {
    fn default() -> Self {
        Self::new(DEFAULT_WINDOW)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::anti_loop::hash_text;

    #[test]
    fn single_copy_counts_a_burst_once_but_a_real_second_copy_again() {
        let mut d = DoubleCopyDetector::default();
        let t0 = Instant::now();
        let h = hash_text("Where are you?");
        assert!(d.on_single(h, t0));
        assert!(!d.on_single(h, t0 + Duration::from_millis(3)), "second update of the same copy");
        assert!(d.on_single(h, t0 + Duration::from_millis(600)), "the user copied it again");
        assert!(d.on_single(hash_text("other"), t0 + Duration::from_millis(601)), "new text at once");
    }

    #[test]
    fn two_updates_within_window_trigger() {
        let mut d = DoubleCopyDetector::default();
        let t0 = Instant::now();
        let h = hash_text("你好");
        assert!(!d.on_update(h, t0));
        assert!(d.on_update(h, t0 + Duration::from_millis(250)));
    }

    #[test]
    fn single_update_does_not_trigger() {
        let mut d = DoubleCopyDetector::default();
        let t0 = Instant::now();
        assert!(!d.on_update(hash_text("a"), t0));
    }

    #[test]
    fn too_slow_does_not_trigger() {
        let mut d = DoubleCopyDetector::default();
        let t0 = Instant::now();
        let h = hash_text("x");
        assert!(!d.on_update(h, t0));
        assert!(!d.on_update(h, t0 + Duration::from_millis(700)));
        // ...but that slow second copy can start a new pair.
        assert!(d.on_update(h, t0 + Duration::from_millis(900)));
    }

    #[test]
    fn different_content_does_not_trigger() {
        let mut d = DoubleCopyDetector::default();
        let t0 = Instant::now();
        assert!(!d.on_update(hash_text("a"), t0));
        assert!(!d.on_update(hash_text("b"), t0 + Duration::from_millis(100)));
    }

    #[test]
    fn same_copy_burst_counts_once() {
        let mut d = DoubleCopyDetector::default();
        let t0 = Instant::now();
        let h = hash_text("a");
        assert!(!d.on_update(h, t0));
        assert!(!d.on_update(h, t0 + Duration::from_millis(5)));
        assert!(d.on_update(h, t0 + Duration::from_millis(300)));
    }

    #[test]
    fn triple_copy_triggers_once() {
        let mut d = DoubleCopyDetector::default();
        let t0 = Instant::now();
        let h = hash_text("a");
        assert!(!d.on_update(h, t0));
        assert!(d.on_update(h, t0 + Duration::from_millis(200)));
        assert!(!d.on_update(h, t0 + Duration::from_millis(400)));
    }
}
