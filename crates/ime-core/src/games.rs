//! Per-game profiles (design D5): a game's own words, layered over the base
//! lexicon while that game's window is in front. Data in
//! `data/games.vi-en.json`, embedded and parsed once.
//!
//! A game is recognised from two plain names the caller reads from Windows:
//! the exe file name of the window's process and the window title (for
//! browser games). This module never touches a game; it only compares names.

use crate::lexicon::{Entry, RawEntry};
use crate::telex::strip;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

const DATA: &str = include_str!("../data/games.vi-en.json");

#[derive(Deserialize)]
struct Pack {
    games: Vec<RawGame>,
}

#[derive(Deserialize)]
struct RawGame {
    id: String,
    name: String,
    exe: Vec<String>,
    title: Vec<String>,
    entries: Vec<RawEntry>,
}

#[derive(Debug)]
pub struct Game {
    pub id: String,
    /// Display name, shown in the preview and the bar.
    pub name: String,
    exe: Vec<String>,
    title: Vec<String>,
    entries: Vec<Entry>,
    exact: HashMap<String, usize>,
    loose: HashMap<String, usize>,
    max_words: usize,
}

impl Game {
    /// Exact match on a lower-case, single-spaced key.
    pub fn exact(&self, key: &str) -> Option<&Entry> {
        self.exact.get(key).map(|&i| &self.entries[i])
    }

    /// Match ignoring every diacritic.
    pub fn loose(&self, key: &str) -> Option<&Entry> {
        self.loose.get(&strip(key)).map(|&i| &self.entries[i])
    }

    /// Longest key, in words.
    pub fn max_words(&self) -> usize {
        self.max_words
    }

    /// This game's terms that occur in `sentence` (whole words, with or
    /// without diacritics), longest first, at most `max`: the glossary sent
    /// to the AI with the sentence, so it says them the way players do.
    pub fn glossary(&self, sentence: &str, max: usize) -> Vec<(String, String)> {
        let words: Vec<String> = sentence.split_whitespace().map(|w| strip(&w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())).collect();
        let mut found: Vec<&Entry> = Vec::new();
        for e in &self.entries {
            let key: Vec<String> = e.key.split_whitespace().map(strip).collect();
            if e.en.is_empty() || key.is_empty() || found.iter().any(|f| f.key == e.key) {
                continue;
            }
            if words.windows(key.len()).any(|w| w == key.as_slice()) {
                found.push(e);
            }
        }
        found.sort_by_key(|e| std::cmp::Reverse(e.key.split_whitespace().count()));
        found.into_iter().take(max).map(|e| (e.key.clone(), e.en.clone())).collect()
    }
}

fn games() -> &'static [Game] {
    static GAMES: OnceLock<Vec<Game>> = OnceLock::new();
    GAMES.get_or_init(|| {
        // Compiled in and checked by the tests below: a parse failure is a
        // build defect, not a runtime condition.
        let pack: Pack = serde_json::from_str(DATA).expect("embedded games JSON is valid");
        pack.games
            .into_iter()
            .map(|g| {
                let entries: Vec<Entry> = g.entries.into_iter().map(RawEntry::into_entry).collect();
                let mut exact = HashMap::new();
                let mut loose = HashMap::new();
                for (i, e) in entries.iter().enumerate() {
                    exact.entry(e.key.clone()).or_insert(i);
                    loose.entry(strip(&e.key)).or_insert(i);
                }
                let max_words = entries.iter().map(|e| e.key.split(' ').count()).max().unwrap_or(1);
                Game { id: g.id, name: g.name, exe: g.exe, title: g.title, entries, exact, loose, max_words }
            })
            .collect()
    })
}

/// Parse the profiles now (call at startup so the first key press is fast).
pub fn warm() {
    let _ = games();
}

/// The profile for a window, from its process exe file name (e.g.
/// `cs2.exe`, any case) and its title. The exe name wins; the title is only
/// for browser games.
pub fn find(exe: &str, title: &str) -> Option<&'static Game> {
    let exe = exe.to_lowercase();
    let title = title.to_lowercase();
    let all = games();
    all.iter()
        .find(|g| !exe.is_empty() && g.exe.contains(&exe))
        .or_else(|| all.iter().find(|g| g.title.iter().any(|t| title.contains(t.as_str()))))
}

pub fn by_id(id: &str) -> Option<&'static Game> {
    games().iter().find(|g| g.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexicon::has_marks;
    use std::collections::HashSet;

    #[test]
    fn data_parses_and_ids_are_unique() {
        let mut ids = HashSet::new();
        assert!(games().len() >= 5);
        for g in games() {
            assert!(ids.insert(g.id.clone()), "duplicate id {}", g.id);
            assert!(!g.entries.is_empty() && !g.name.is_empty());
            assert!(!g.exe.is_empty() || !g.title.is_empty(), "{} can never match", g.id);
            for name in g.exe.iter().chain(&g.title) {
                assert_eq!(*name, name.to_lowercase(), "{}: match names are lower-case", g.id);
            }
            assert!(g.exe.iter().all(|e| e.ends_with(".exe")), "{}", g.id);
        }
    }

    #[test]
    fn keys_are_clean_unique_and_typable() {
        for g in games() {
            let mut seen = HashSet::new();
            for e in &g.entries {
                let k = &e.key;
                assert_eq!(*k, k.to_lowercase(), "{}: {k:?}", g.id);
                assert!(!k.contains("  ") && k.trim() == k, "{}: {k:?}", g.id);
                assert!(seen.insert(k.clone()), "{}: duplicate {k:?}", g.id);
                for word in k.split(' ').filter(|w| has_marks(w)) {
                    assert_eq!(crate::telex::convert(&crate::telex::to_telex(word)), word, "{}: {k:?}", g.id);
                }
            }
        }
    }

    #[test]
    fn finds_by_exe_any_case_then_by_title() {
        assert_eq!(find("TslGame.exe", "").map(|g| g.id.as_str()), Some("pubg"));
        assert_eq!(find("League of Legends.exe", "League of Legends (TM) Client").map(|g| g.id.as_str()), Some("lol"));
        let browser = find("msedge.exe", "skribbl - Free Multiplayer Drawing & Guessing Game - Personal - Microsoft Edge");
        assert_eq!(browser.map(|g| g.id.as_str()), Some("skribbl"));
        assert!(find("notepad.exe", "Untitled - Notepad").is_none());
        assert!(find("", "").is_none());
    }

    #[test]
    fn overlay_lookups() {
        let pubg = by_id("pubg").unwrap();
        assert_eq!(pubg.exact("cứu").map(|e| e.en.as_str()), Some("revive"));
        assert_eq!(pubg.loose("cuu").map(|e| e.en.as_str()), Some("revive"));
        assert!(pubg.exact("rừng").is_none(), "base words are not copied into profiles");
    }

    #[test]
    fn glossary_lists_the_game_terms_in_the_sentence() {
        let lol = by_id("lol").unwrap();
        let g = lol.glossary("đợi rồng ngàn tuổi rồi phá trụ nhé", 10);
        assert_eq!(g[0], ("rồng ngàn tuổi".to_string(), "elder drake".to_string()), "longest first");
        assert!(g.iter().any(|(k, _)| k == "phá trụ"));
        assert!(g.iter().any(|(k, _)| k == "rồng"));
        assert_eq!(lol.glossary("di pha tru", 10).first().map(|e| e.1.as_str()), Some("take turret"), "typed without marks");
        assert!(lol.glossary("trụ", 0).is_empty());
        assert!(lol.glossary("trường học", 10).is_empty(), "whole words only");
    }
}
