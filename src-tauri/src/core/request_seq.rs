//! Monotonic request ids so stale in-flight responses can be ignored.

use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Default)]
pub struct RequestSequencer {
    latest: AtomicU64,
}

impl RequestSequencer {
    /// Allocate a new id; it becomes the latest.
    pub fn next(&self) -> u64 {
        self.latest.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// True if no newer request has been issued since `id`.
    pub fn is_latest(&self, id: u64) -> bool {
        self.latest.load(Ordering::SeqCst) == id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_ids_are_detected() {
        let s = RequestSequencer::default();
        let a = s.next();
        assert!(s.is_latest(a));
        let b = s.next();
        assert!(b > a);
        assert!(!s.is_latest(a));
        assert!(s.is_latest(b));
    }
}
