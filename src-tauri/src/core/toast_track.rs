//! Pure rules for the read popup when people copy fast and read long text.
//!
//! - `InboundGate`: every double copy gets an id. Results may arrive out of
//!   order; one is shown only if nothing newer is already on screen. Requests
//!   are never cancelled just because a newer copy came in (that starved the
//!   popup whenever copies came faster than the provider answered).
//! - `follow_origin`: where the popup window goes when it follows the cursor.
//! - `hit`: whether the cursor is over a card (anchored mode: hover to read).

use super::placement::Rect;

/// Most translations of copied text in flight at once. Older ones beyond
/// this are cancelled (they could only be overtaken anyway); protects quota.
pub const MAX_INFLIGHT: usize = 3;

/// Cursor-to-card gap in DIPs when the popup follows the cursor.
pub const FOLLOW_GAP_DIP: f64 = 18.0;

/// After the cursor leaves a card (or it is unpinned), it stays at least this long.
pub const RESUME_MIN_MS: u64 = 1500;

#[derive(Debug, Default)]
pub struct InboundGate {
    requested: u64,
    shown: u64,
}

impl InboundGate {
    /// A new double copy: its id (strictly increasing).
    pub fn request(&mut self) -> u64 {
        self.requested += 1;
        self.requested
    }

    /// May the result of `id` be shown? True if nothing newer is on screen.
    pub fn try_show(&mut self, id: u64) -> bool {
        if id > self.shown {
            self.shown = id;
            true
        } else {
            false
        }
    }

    /// A copy newer than `id` is still waiting for its translation.
    pub fn newer_pending(&self, id: u64) -> bool {
        self.requested > id.max(self.shown)
    }

    /// Ids older than this can no longer be shown (cancel them).
    pub fn shown(&self) -> u64 {
        self.shown
    }
}

/// Is the physical point `(x, y)` inside `r`?
pub fn hit(r: &Rect, x: i32, y: i32) -> bool {
    x >= r.x && y >= r.y && x < r.x + r.w && y < r.y + r.h
}

/// Window origin (physical px) that puts the card (size `card_w` x `card_h`,
/// at the window's top-left after `inset` px of padding) just below-right of
/// the cursor, flipped left/up near the work-area edges and kept inside it.
pub fn follow_origin(cursor: (i32, i32), card_w: i32, card_h: i32, inset: i32, work: Rect, scale: f64) -> (i32, i32) {
    let scale = if scale.is_finite() { scale.clamp(0.5, 5.0) } else { 1.0 };
    let gap = (FOLLOW_GAP_DIP * scale).round() as i32;
    let (cx, cy) = cursor;
    let right = work.x + work.w;
    let bottom = work.y + work.h;
    // Card's top-left on screen.
    let mut x = cx + gap;
    if x + card_w > right {
        x = cx - gap - card_w;
    }
    let mut y = cy + gap;
    if y + card_h > bottom {
        y = cy - gap - card_h;
    }
    let x = x.clamp(work.x, (right - card_w).max(work.x));
    let y = y.clamp(work.y, (bottom - card_h).max(work.y));
    (x - inset, y - inset)
}

/// Time left on screen once a card stops being held (hover ends, unpinned).
pub fn resume_ms(remaining_ms: u64) -> u64 {
    remaining_ms.max(RESUME_MIN_MS)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: Rect = Rect { x: 0, y: 0, w: 1920, h: 1040 };

    #[test]
    fn slow_answers_still_show_when_copies_come_fast() {
        // Copies 1..4 every 0.9 s, each answer takes ~1.2 s: answers arrive 1,2,3,4.
        let mut g = InboundGate::default();
        let ids: Vec<u64> = (0..4).map(|_| g.request()).collect();
        assert!(g.try_show(ids[0]));
        assert!(g.newer_pending(ids[0]), "the card can say a newer copy is coming");
        assert!(g.try_show(ids[1]));
        assert!(g.try_show(ids[2]));
        assert!(g.try_show(ids[3]));
        assert!(!g.newer_pending(ids[3]));
    }

    #[test]
    fn a_late_older_answer_never_replaces_a_newer_one() {
        let mut g = InboundGate::default();
        let a = g.request();
        let b = g.request();
        assert!(g.try_show(b)); // b was a cache hit or faster
        assert!(!g.try_show(a));
        assert_eq!(g.shown(), b);
    }

    #[test]
    fn hit_test() {
        let r = Rect { x: 100, y: 50, w: 200, h: 80 };
        assert!(hit(&r, 100, 50));
        assert!(hit(&r, 299, 129));
        assert!(!hit(&r, 300, 60));
        assert!(!hit(&r, 150, 49));
    }

    #[test]
    fn follow_sits_below_right_and_flips_at_edges() {
        // 100% scale, card 380x120, inset 8.
        assert_eq!(follow_origin((500, 400), 380, 120, 8, WORK, 1.0), (500 + 18 - 8, 400 + 18 - 8));
        // Near the right edge: card goes left of the cursor.
        let (x, _) = follow_origin((1800, 400), 380, 120, 8, WORK, 1.0);
        assert_eq!(x + 8, 1800 - 18 - 380);
        // Near the bottom: card goes above the cursor.
        let (_, y) = follow_origin((500, 1000), 380, 120, 8, WORK, 1.0);
        assert_eq!(y + 8, 1000 - 18 - 120);
        // A card taller than the screen stays inside it.
        let (_, y) = follow_origin((500, 10), 380, 2000, 8, WORK, 1.0);
        assert_eq!(y + 8, 0);
    }

    #[test]
    fn follow_uses_monitor_offset_and_scale() {
        let second = Rect { x: 1920, y: 0, w: 2560, h: 1400 };
        let (x, y) = follow_origin((2000, 100), 760, 200, 16, second, 2.0);
        assert_eq!((x + 16, y + 16), (2000 + 36, 100 + 36));
    }

    #[test]
    fn resume_gives_time_to_finish_reading() {
        assert_eq!(resume_ms(200), RESUME_MIN_MS);
        assert_eq!(resume_ms(4000), 4000);
    }
}
