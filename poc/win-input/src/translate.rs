//! Fast tier: typed Telex -> Vietnamese -> English with the built-in lexicon.
//! Pure logic, no Win32, no network; runs on every key press.
//!
//! Words are matched greedily, longest phrase first (up to
//! `lexicon::MAX_WORDS`). For each phrase it tries, in order: the Vietnamese
//! form exactly, the raw typed form exactly (teen-code, English game words),
//! then the Vietnamese form ignoring diacritics (text typed without marks).
//! A word it does not know is sent as typed and listed in `unknown`.
//!
//! Mixed chat: some English words also read as Vietnamese ("no" / nó, "do" /
//! đồ, "did" / đi). Instead of a fixed rule, the sentence votes: words that
//! can only be Vietnamese (Telex marks, lexicon words with diacritics) against
//! words that can only be English. The ambiguous words follow the majority,
//! and a tie keeps them as typed. "I do" stays "I do"; "lay do di" becomes
//! "take items".

use crate::lexicon::{self, MAX_WORDS};
use crate::telex;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Translation {
    /// What the user typed, shown as Vietnamese.
    pub source: String,
    /// The English sentence: exactly what Enter sends.
    pub text: String,
    /// Words not in the lexicon (as shown in `source`).
    pub unknown: Vec<String>,
}

struct Chunk {
    lead: String,
    raw: String,
    vi: String,
    trail: String,
    /// Reads both as an English word and as a Vietnamese lexicon word.
    ambiguous: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lean {
    Vietnamese,
    English,
}

/// Classify each word and let the sentence vote (see the module comment).
fn vote(cs: &mut [Chunk]) -> Lean {
    let (mut vi_votes, mut en_votes) = (0, 0);
    for c in cs.iter_mut().filter(|c| !c.raw.is_empty()) {
        let raw = c.raw.to_lowercase();
        let vi = c.vi.to_lowercase();
        let english = lexicon::is_english(&raw);
        let viet = lexicon::vietnamese_reading(&vi) || vi != raw;
        c.ambiguous = english && viet;
        match (english, viet) {
            (true, false) => en_votes += 1,
            (false, true) => vi_votes += 1,
            _ => {}
        }
    }
    if vi_votes > en_votes { Lean::Vietnamese } else { Lean::English }
}

fn chunks(input: &str) -> Vec<Chunk> {
    input
        .split_whitespace()
        .map(|piece| {
            let start = piece.find(|c: char| c.is_alphanumeric()).unwrap_or(piece.len());
            let end = piece
                .char_indices()
                .rev()
                .find(|(_, c)| c.is_alphanumeric())
                .map_or(start, |(i, c)| i + c.len_utf8())
                .max(start);
            let raw = &piece[start..end];
            Chunk {
                lead: piece[..start].to_string(),
                raw: raw.to_string(),
                vi: telex::convert(raw),
                trail: piece[end..].to_string(),
                ambiguous: false,
            }
        })
        .collect()
}

fn join(parts: &[Chunk], f: impl Fn(&Chunk) -> &str) -> String {
    parts.iter().map(|c| f(c).to_lowercase()).collect::<Vec<_>>().join(" ")
}

/// Find the phrase starting at `i`: (number of words, English).
fn match_at(cs: &[Chunk], i: usize, lean: Lean) -> Option<(usize, &'static str)> {
    for len in (1..=MAX_WORDS.min(cs.len() - i)).rev() {
        let part = &cs[i..i + len];
        // A phrase never crosses punctuation.
        let broken = part.iter().any(|c| c.raw.is_empty())
            || part[..len - 1].iter().any(|c| !c.trail.is_empty())
            || part[1..].iter().any(|c| !c.lead.is_empty());
        if broken {
            continue;
        }
        let raw = join(part, |c| &c.raw);
        if lean == Lean::English && part.iter().any(|c| c.ambiguous) {
            // An English-leaning sentence keeps "no", "do", "did" as English.
            if let Some(en) = lexicon::exact(&raw) {
                return Some((len, en));
            }
            continue;
        }
        let vi = join(part, |c| &c.vi);
        if let Some(en) = lexicon::exact(&vi).or_else(|| lexicon::exact(&raw)).or_else(|| lexicon::loose(&vi)) {
            return Some((len, en));
        }
    }
    None
}

/// The word as shown: the raw form when only the raw form is a known word
/// ("farm" stays "farm" instead of Telex "fảm").
fn shown(c: &Chunk) -> &str {
    let vi = c.vi.to_lowercase();
    let raw = c.raw.to_lowercase();
    if vi != raw && lexicon::exact(&vi).is_none() && lexicon::exact(&raw).is_some() { &c.raw } else { &c.vi }
}

pub fn translate(input: &str) -> Translation {
    let mut cs = chunks(input);
    let lean = vote(&mut cs);
    let source = cs.iter().map(|c| format!("{}{}{}", c.lead, shown(c), c.trail)).collect::<Vec<_>>().join(" ");
    let last_word = cs.iter().rposition(|c| !c.raw.is_empty());
    let mut out: Vec<String> = Vec::new();
    let mut unknown = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = &cs[i];
        let found = match_at(&cs, i, lean);
        let (len, en) = match found {
            Some((len, en)) => {
                // A final "đi" after other words is the imperative particle:
                // "đi rừng đi" -> "go jungle".
                let particle = len == 1 && Some(i) == last_word && i > 0 && telex::strip(&c.vi) == "di";
                (len, if particle { "" } else { en })
            }
            None if c.raw.is_empty() || c.raw.chars().all(|ch| ch.is_ascii_digit()) => (1, ""),
            None => {
                // English words are known: they are sent as typed on purpose.
                if !lexicon::is_english(&c.raw.to_lowercase()) {
                    unknown.push(shown(c).to_string());
                }
                (1, "")
            }
        };
        let lead = &cs[i].lead;
        let trail = &cs[i + len - 1].trail;
        let word = match (en.is_empty(), c.raw.is_empty()) {
            (false, _) => en.to_string(),
            // Unknown word or a number: send as typed.
            (true, false) if found.is_none() => c.raw.clone(),
            _ => String::new(),
        };
        if word.is_empty() {
            // Dropped particle: keep its punctuation on the previous word.
            let punct = format!("{lead}{trail}");
            match out.last_mut() {
                Some(prev) => prev.push_str(&punct),
                None if !punct.is_empty() => out.push(punct),
                None => {}
            }
        } else {
            out.push(format!("{lead}{word}{trail}"));
        }
        i += len;
    }
    Translation { source, text: out.join(" "), unknown }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en(typed: &str) -> String {
        translate(typed).text
    }

    #[test]
    fn word_by_word_as_you_type() {
        assert_eq!(en("ddi"), "go");
        assert_eq!(en("ddi rwngf"), "go jungle");
        assert_eq!(en("ddi rwngf ddi"), "go jungle");
        assert_eq!(translate("ddi rwngf ddi").source, "đi rừng đi");
    }

    #[test]
    fn typed_without_diacritics() {
        assert_eq!(en("di rung di"), "go jungle");
        assert_eq!(en("cuu toi"), "help me");
        assert_eq!(en("ve nha"), "recall");
    }

    #[test]
    fn longest_phrase_wins() {
        assert_eq!(en("gom laij"), "group up");
        assert_eq!(en("mid nguy hieemr"), "mid danger");
        assert_eq!(en("caanr thaanj, ddichj owr buij"), "careful, enemy at bush");
        assert_eq!(en("owr ddaay"), "here");
    }

    #[test]
    fn teen_code_and_game_words_stay_raw() {
        assert_eq!(en("ko dc"), "no ok");
        assert_eq!(en("farm ddi"), "farm");
        assert_eq!(translate("farm").source, "farm");
        assert_eq!(en("gg wp"), "gg wp");
    }

    #[test]
    fn particles_numbers_and_punctuation() {
        assert_eq!(en("ddowij tooi nhes!"), "wait for me!");
        assert_eq!(en("15 phuts"), "15 min");
        assert_eq!(en("cuwus!!"), "help!!");
        assert_eq!(en("?"), "?");
    }

    #[test]
    fn unknown_words_are_sent_as_typed_and_listed() {
        let t = translate("ddi xyzw");
        assert_eq!(t.text, "go xyzw");
        assert_eq!(t.unknown, vec![telex::convert("xyzw")]);
        assert!(translate("ddi rwngf").unknown.is_empty());
    }

    #[test]
    fn english_words_survive_in_english_sentences() {
        assert_eq!(en("I did"), "I did");
        assert_eq!(en("no"), "no");
        assert_eq!(en("I do"), "I do");
        assert_eq!(en("site a"), "site a");
        assert_eq!(en("ban him"), "ban him");
        assert_eq!(en("you may go"), "you may go");
        assert!(translate("I did").unknown.is_empty(), "English words are not 'unknown'");
    }

    #[test]
    fn the_same_words_become_vietnamese_in_vietnamese_sentences() {
        assert_eq!(en("lay do di"), "take items");
        assert_eq!(en("may oi"), "you");
        assert_eq!(en("did rung"), "go jungle");
        assert_eq!(en("no o mid"), "they at mid");
    }

    #[test]
    fn empty_input() {
        assert_eq!(translate(""), Translation::default());
        assert_eq!(en("nhes"), "");
    }
}
