//! RAM-only recent history (max 10). Zeroized on removal and on exit.

use super::lang::Lang;
use super::router::Direction;
use serde::Serialize;
use std::collections::VecDeque;
use zeroize::Zeroize;

pub const MAX_HISTORY: usize = 10;

#[derive(Debug, Clone, Serialize)]
pub struct HistoryEntry {
    pub id: u64,
    pub direction: Direction,
    pub source_badge: String,
    pub target: Lang,
    pub source_text: String,
    pub translated_text: String,
}

impl Drop for HistoryEntry {
    fn drop(&mut self) {
        self.source_text.zeroize();
        self.translated_text.zeroize();
    }
}

#[derive(Debug, Default)]
pub struct RamHistory {
    next_id: u64,
    items: VecDeque<HistoryEntry>,
}

impl RamHistory {
    /// Insert newest first; the oldest entry beyond [`MAX_HISTORY`] is dropped.
    pub fn push(
        &mut self,
        direction: Direction,
        source_badge: &str,
        target: Lang,
        source_text: &str,
        translated_text: &str,
    ) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.items.push_front(HistoryEntry {
            id,
            direction,
            source_badge: source_badge.to_string(),
            target,
            source_text: source_text.to_string(),
            translated_text: translated_text.to_string(),
        });
        while self.items.len() > MAX_HISTORY {
            self.items.pop_back();
        }
        id
    }

    /// Newest first.
    pub fn items(&self) -> impl Iterator<Item = &HistoryEntry> {
        self.items.iter()
    }

    pub fn get(&self, id: u64) -> Option<&HistoryEntry> {
        self.items.iter().find(|e| e.id == id)
    }

    /// Most recent outbound source text (for Up-arrow recall).
    pub fn last_outbound_source(&self) -> Option<&str> {
        self.items
            .iter()
            .find(|e| e.direction == Direction::Outbound)
            .map(|e| e.source_text.as_str())
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_last_ten_newest_first() {
        let mut h = RamHistory::default();
        for i in 0..15 {
            h.push(Direction::Inbound, "ZH", Lang::Vi, &format!("s{i}"), &format!("t{i}"));
        }
        assert_eq!(h.len(), MAX_HISTORY);
        let first = h.items().next().unwrap();
        assert_eq!(first.translated_text, "t14");
        assert!(h.items().all(|e| e.source_text != "s4"));
    }

    #[test]
    fn recall_last_outbound() {
        let mut h = RamHistory::default();
        assert!(h.last_outbound_source().is_none());
        h.push(Direction::Outbound, "VI", Lang::ZhCn, "đi mid", "去中路");
        h.push(Direction::Inbound, "ZH", Lang::Vi, "你好", "xin chào");
        assert_eq!(h.last_outbound_source(), Some("đi mid"));
        let id = h.items().nth(1).unwrap().id;
        assert_eq!(h.get(id).unwrap().translated_text, "去中路");
    }
}
