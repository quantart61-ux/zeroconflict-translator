//! Clipboard anti-loop guard: suppresses events caused by our own clipboard writes.
//!
//! Only SHA-256 digests are kept (never the text), each with a short expiry.

use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub const DEFAULT_SUPPRESSION: Duration = Duration::from_millis(1500);
const MAX_ENTRIES: usize = 16;

pub type TextHash = [u8; 32];

/// SHA-256 over the text after normalizing line endings (`\r\n` / `\r` -> `\n`)
/// and trimming surrounding whitespace: clipboard managers and editors commonly
/// rewrite line endings or add/strip a trailing newline when they re-copy text.
pub fn hash_text(text: &str) -> TextHash {
    let trimmed = text.trim();
    let mut h = Sha256::new();
    let mut chars = trimmed.chars().peekable();
    let mut buf = [0u8; 4];
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            h.update(b"\n");
        } else {
            h.update(c.encode_utf8(&mut buf).as_bytes());
        }
    }
    h.finalize().into()
}

#[derive(Debug)]
pub struct AntiLoopGuard {
    window: Duration,
    entries: VecDeque<(TextHash, Instant)>,
}

impl Default for AntiLoopGuard {
    fn default() -> Self {
        Self::new(DEFAULT_SUPPRESSION)
    }
}

impl AntiLoopGuard {
    pub fn new(window: Duration) -> Self {
        Self { window, entries: VecDeque::new() }
    }

    fn prune(&mut self, now: Instant) {
        let window = self.window;
        self.entries.retain(|(_, at)| now.saturating_duration_since(*at) <= window);
    }

    /// Record a programmatic clipboard write.
    pub fn register(&mut self, text: &str, now: Instant) {
        self.prune(now);
        if self.entries.len() >= MAX_ENTRIES {
            self.entries.pop_front();
        }
        self.entries.push_back((hash_text(text), now));
    }

    /// Undo the most recent [`register`](Self::register) of `text` (the clipboard
    /// write failed, so a manual copy of the same text must not be suppressed).
    pub fn forget(&mut self, text: &str) {
        let h = hash_text(text);
        if let Some(pos) = self.entries.iter().rposition(|(eh, _)| *eh == h) {
            self.entries.remove(pos);
        }
    }

    /// True if `text` matches one of our own writes inside the suppression window.
    pub fn is_self_generated(&mut self, text: &str, now: Instant) -> bool {
        self.prune(now);
        let h = hash_text(text);
        self.entries.iter().any(|(eh, _)| *eh == h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suppresses_within_window_and_accepts_after_expiry() {
        let mut g = AntiLoopGuard::default();
        let t0 = Instant::now();
        g.register("你好", t0);
        assert!(g.is_self_generated("你好", t0 + Duration::from_millis(100)));
        assert!(g.is_self_generated("  你好\n", t0 + Duration::from_millis(1400)));
        assert!(!g.is_self_generated("你好", t0 + Duration::from_millis(1600)));
    }

    #[test]
    fn line_endings_do_not_change_the_hash() {
        assert_eq!(hash_text("a\nb\nc"), hash_text("a\r\nb\r\nc\r\n"));
        assert_eq!(hash_text("a\nb"), hash_text("a\rb"));
        assert_ne!(hash_text("a\nb"), hash_text("a b"));
        let mut g = AntiLoopGuard::default();
        let t0 = Instant::now();
        g.register("dòng 1\ndòng 2", t0);
        assert!(g.is_self_generated("dòng 1\r\ndòng 2", t0));
    }

    #[test]
    fn forget_removes_a_failed_write() {
        let mut g = AntiLoopGuard::default();
        let t0 = Instant::now();
        g.register("keep", t0);
        g.register("failed", t0);
        g.forget("failed");
        assert!(!g.is_self_generated("failed", t0));
        assert!(g.is_self_generated("keep", t0));
    }

    #[test]
    fn different_text_is_not_suppressed() {
        let mut g = AntiLoopGuard::default();
        let t0 = Instant::now();
        g.register("hello", t0);
        assert!(!g.is_self_generated("hello world", t0));
    }

    #[test]
    fn bounded_memory() {
        let mut g = AntiLoopGuard::default();
        let t0 = Instant::now();
        for i in 0..100 {
            g.register(&format!("t{i}"), t0);
        }
        assert!(g.entries.len() <= MAX_ENTRIES);
        assert!(g.is_self_generated("t99", t0));
    }
}
