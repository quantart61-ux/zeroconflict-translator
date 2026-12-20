//! The game-chat lexicon: data in `data/lexicon.vi-en.json`, embedded in the
//! binary, parsed once.
//!
//! Keys are lower-case, single-spaced, precomposed Unicode, classic tone style
//! (hòa, thủy). A key can also be teen-code or an English game word typed as
//! is ("ko", "dc", "gg", "farm"). An empty value is a particle that is dropped
//! ("nhé", "nha", "ạ"). When two keys look the same without diacritics, the
//! one listed first wins for text typed without diacritics, so the more common
//! chat meaning comes first ("tôi" before "tới", "mất" before "mắt").
//!
//! `english_words` lists common English chat words. Some also read as
//! Vietnamese once the diacritics are gone ("no" / nó, "do" / đồ) or once
//! Telex has run ("did" / đi, "as" / á); the translator lets the sentence vote
//! on those (see `translate.rs`).

use crate::telex::strip;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

const DATA: &str = include_str!("../data/lexicon.vi-en.json");

#[derive(Deserialize)]
struct Pack {
    english_words: Vec<String>,
    sections: Vec<Section>,
}

#[derive(Deserialize)]
struct Section {
    #[allow(dead_code)]
    name: String,
    entries: Vec<(String, String)>,
}

struct Lexicon {
    /// Every entry in file order.
    entries: Vec<(String, String)>,
    exact: HashMap<String, usize>,
    /// Diacritic-free key -> index of the first entry with that shape.
    loose: HashMap<String, usize>,
    english: HashSet<String>,
    max_words: usize,
}

fn lexicon() -> &'static Lexicon {
    static LEX: OnceLock<Lexicon> = OnceLock::new();
    LEX.get_or_init(|| {
        // The data is compiled in and checked by the tests below, so a parse
        // failure here is a build defect, not a runtime condition.
        let pack: Pack = serde_json::from_str(DATA).expect("embedded lexicon JSON is valid");
        let entries: Vec<(String, String)> = pack.sections.into_iter().flat_map(|s| s.entries).collect();
        let mut exact = HashMap::new();
        let mut loose = HashMap::new();
        for (i, (k, _)) in entries.iter().enumerate() {
            exact.entry(k.clone()).or_insert(i);
            loose.entry(strip(k)).or_insert(i);
        }
        let max_words = entries.iter().map(|(k, _)| k.split(' ').count()).max().unwrap_or(1);
        Lexicon { entries, exact, loose, english: pack.english_words.into_iter().collect(), max_words }
    })
}

/// Parse the lexicon now (call at startup so the first key press is fast).
pub fn warm() {
    let _ = lexicon();
}

fn has_marks(s: &str) -> bool {
    strip(s) != s
}

/// Exact match on a lower-case, single-spaced key.
pub fn exact(key: &str) -> Option<&'static str> {
    let lex = lexicon();
    lex.exact.get(key).map(|&i| lex.entries[i].1.as_str())
}

/// Match ignoring every diacritic.
pub fn loose(key: &str) -> Option<&'static str> {
    let lex = lexicon();
    lex.loose.get(&strip(key)).map(|&i| lex.entries[i].1.as_str())
}

/// True when `word` (lower-case) can be read as a Vietnamese word with
/// diacritics from the lexicon: "di" (đi), "rung" (rừng), "no" (nó).
/// Teen-code and English game words ("ko", "gg") do not count.
pub fn vietnamese_reading(word: &str) -> bool {
    let lex = lexicon();
    (has_marks(word) && exact(word).is_some()) || lex.loose.get(&strip(word)).is_some_and(|&i| has_marks(&lex.entries[i].0))
}

pub fn is_english(word: &str) -> bool {
    lexicon().english.contains(word)
}

/// Longest key, in words.
pub fn max_words() -> usize {
    lexicon().max_words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_parses_and_is_not_empty() {
        assert!(lexicon().entries.len() > 250);
        assert!(lexicon().english.len() > 100);
        assert!((2..=4).contains(&max_words()));
    }

    #[test]
    fn keys_are_clean_and_unique() {
        let mut seen = HashSet::new();
        for (k, _) in &lexicon().entries {
            assert_eq!(*k, k.to_lowercase(), "key {k:?} must be lower-case");
            assert!(!k.is_empty() && !k.contains("  ") && k.trim() == k, "key {k:?} spacing");
            assert!(seen.insert(k.clone()), "duplicate key {k:?}");
        }
    }

    #[test]
    fn exact_and_loose() {
        assert_eq!(exact("rừng"), Some("jungle"));
        assert_eq!(loose("rung"), Some("jungle"));
        assert_eq!(loose("toi"), Some("I"), "tôi wins over tới");
        assert_eq!(loose("di"), Some("go"));
        assert_eq!(exact("nhé"), Some(""));
        assert_eq!(exact("unknownword"), None);
    }

    #[test]
    fn vietnamese_readings() {
        assert!(vietnamese_reading("di"));
        assert!(vietnamese_reading("no"), "nó");
        assert!(vietnamese_reading("đi"));
        assert!(!vietnamese_reading("gg"));
        assert!(!vietnamese_reading("ko"));
        assert!(!vietnamese_reading("the"));
    }

    #[test]
    fn every_vietnamese_key_can_be_typed_in_telex() {
        // Catches keys written in a tone style the Telex converter never
        // produces ("hoà" instead of "hòa"): those could never match.
        for (k, _) in &lexicon().entries {
            for word in k.split(' ').filter(|w| has_marks(w)) {
                assert_eq!(crate::telex::convert(&crate::telex::to_telex(word)), word, "key {k:?}");
            }
        }
    }

    #[test]
    fn english_list_is_clean() {
        let raw: Pack = serde_json::from_str(DATA).unwrap();
        let mut seen = HashSet::new();
        for w in &raw.english_words {
            assert_eq!(*w, w.to_lowercase());
            assert!(seen.insert(w.clone()), "duplicate {w:?}");
        }
    }
}
