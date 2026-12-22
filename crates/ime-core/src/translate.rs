//! Fast tier: typed Telex -> Vietnamese -> English with the built-in lexicon.
//! Pure logic, no Win32, no network; runs on every key press.
//!
//! Words are matched greedily, longest phrase first (up to
//! `lexicon::max_words()`). For each phrase it tries, in order: the Vietnamese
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
//!
//! The matched words then go through the light grammar (`grammar.rs`), unless
//! the sentence is mostly English.
//!
//! With a game profile (`games.rs`), the game's own words are tried first at
//! every phrase length: "cứu" is "revive" in PUBG, "help" elsewhere.
//!
//! `complete` says whether the sentence is a verified translation (shown as
//! "●", Enter sends it at once). Only these are:
//! - the whole sentence is ONE lexicon or game phrase ("đi rừng", "cứu tôi"),
//!   with numbers, English words and dropped particles ("đi rừng đi") aside;
//! - words that already are English (or numbers), sent as typed ("gg wp").
//!
//! Anything longer goes to the AI ("✦"), even when every word is known and a
//! grammar rule matched: the lexicon gives each word one meaning, so words
//! put side by side are not a translation ("tôi không đi" is not "I don't
//! go"; "bạn chơi tướng gì" is not "you play champ what?"). The grammar
//! still shapes the preview line. A word the lexicon does not know always
//! makes the sentence incomplete.

use crate::games::Game;
use crate::grammar::{self, Unit};
use crate::lexicon::{self, Entry};
use crate::telex;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Translation {
    /// What the user typed, shown as Vietnamese.
    pub source: String,
    /// The English sentence: exactly what Enter sends.
    pub text: String,
    /// Words not in the lexicon (as shown in `source`).
    pub unknown: Vec<String>,
    /// A verified translation, not words put side by side (module comment).
    pub complete: bool,
}

/// Where one unit of the English sentence came from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Origin {
    /// A lexicon or game phrase.
    Phrase,
    /// Sent exactly as typed and correct that way: numbers, English words,
    /// lexicon words whose English is the typed word ("gg", "farm").
    AsTyped,
    /// Not in the lexicon.
    Unknown,
    /// Dropped particle or punctuation only.
    Nothing,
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
/// Also returns whether the sentence is mostly English.
fn vote(cs: &mut [Chunk]) -> (Lean, bool) {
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
    (if vi_votes > en_votes { Lean::Vietnamese } else { Lean::English }, en_votes > vi_votes)
}

fn chunks(input: &str, method: telex::Method) -> Vec<Chunk> {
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
                vi: telex::convert_with(method, raw),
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
fn match_at(cs: &[Chunk], i: usize, lean: Lean, game: Option<&'static Game>) -> Option<(usize, &'static Entry)> {
    let exact = |k: &str| game.and_then(|g| g.exact(k)).or_else(|| lexicon::exact(k));
    let longest = lexicon::max_words().max(game.map_or(1, Game::max_words));
    for len in (1..=longest.min(cs.len() - i)).rev() {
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
            if let Some(en) = exact(&raw) {
                return Some((len, en));
            }
            continue;
        }
        let vi = join(part, |c| &c.vi);
        let in_game = game.and_then(|g| g.exact(&vi).or_else(|| g.exact(&raw)).or_else(|| g.loose(&vi)));
        if let Some(en) = in_game.or_else(|| lexicon::exact(&vi).or_else(|| lexicon::exact(&raw)).or_else(|| lexicon::loose(&vi))) {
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
    let found = |k: &str| lexicon::exact(k).is_some();
    if vi != raw && !found(&vi) && found(&raw) { &c.raw } else { &c.vi }
}

pub fn translate(input: &str) -> Translation {
    translate_for(input, None)
}

/// Translate with a game's own words layered over the base lexicon.
pub fn translate_for(input: &str, game: Option<&'static Game>) -> Translation {
    translate_with(input, game, telex::Method::Telex)
}

/// `translate_for` with the keys typed in the given input method (Telex or VNI).
pub fn translate_with(input: &str, game: Option<&'static Game>, method: telex::Method) -> Translation {
    let mut cs = chunks(input, method);
    let (lean, english) = vote(&mut cs);
    let source = cs.iter().map(|c| format!("{}{}{}", c.lead, shown(c), c.trail)).collect::<Vec<_>>().join(" ");
    let last_word = cs.iter().rposition(|c| !c.raw.is_empty());
    let mut units = Vec::new();
    let mut origins = Vec::new();
    let mut unknown = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = &cs[i];
        let (len, en, tag, origin) = match match_at(&cs, i, lean, game) {
            // A final "đi" after a verb phrase is the imperative particle:
            // "đi rừng đi" -> "go jungle". After a subject or không / chưa /
            // đang / đừng / sẽ it is the verb: "tôi không đi", "mn đi".
            Some((1, _)) if Some(i) == last_word && i > 0 && telex::strip(&c.vi) == "di" && !verb_slot(units.last()) => {
                (1, String::new(), None, Origin::Nothing)
            }
            Some((len, e)) => {
                let typed = join(&cs[i..i + len], |c| &c.raw);
                let origin = if e.en.is_empty() {
                    Origin::Nothing
                } else if e.en.eq_ignore_ascii_case(&typed) {
                    Origin::AsTyped
                } else {
                    Origin::Phrase
                };
                (len, e.en.clone(), e.tag, origin)
            }
            // Punctuation only.
            None if c.raw.is_empty() => (1, String::new(), None, Origin::Nothing),
            None => {
                // Numbers and English words are sent as typed on purpose.
                // Any other word stays in Vietnamese, with its marks when it
                // reads as a Vietnamese syllable ("phowr" -> "phở"), so the
                // other player sees a real word, never half-typed Telex.
                let number = c.raw.chars().all(|ch| ch.is_ascii_digit());
                let english = lexicon::is_english(&c.raw.to_lowercase());
                let origin = if !number && !english {
                    unknown.push(shown(c).to_string());
                    Origin::Unknown
                } else {
                    Origin::AsTyped
                };
                let keep = if !number && !english && c.vi != c.raw && telex::is_syllable(&c.vi) { shown(c) } else { &c.raw };
                (1, keep.to_string(), None, origin)
            }
        };
        units.push(Unit { en, tag, lead: c.lead.clone(), trail: cs[i + len - 1].trail.clone() });
        origins.push(origin);
        i += len;
    }
    let covered = if english { vec![false; units.len()] } else { grammar::apply(&mut units) };
    // A word a rule turned into nothing ("cứu tôi với": the final với) is a
    // particle, not a word that needs a reason to be right.
    for (k, u) in units.iter().enumerate() {
        if covered[k] && u.en.is_empty() && origins[k] == Origin::Phrase {
            origins[k] = Origin::Nothing;
        }
    }
    let complete = sentence_complete(&origins);
    Translation { source, text: render(&units), unknown, complete }
}

/// The whole sentence is a verified translation (see the module comment):
/// no unknown word and at most one lexicon phrase that needed translating.
fn sentence_complete(origins: &[Origin]) -> bool {
    !origins.contains(&Origin::Unknown) && origins.iter().filter(|o| **o == Origin::Phrase).count() <= 1
}

/// True when the previous word expects a verb after it.
fn verb_slot(prev: Option<&Unit>) -> bool {
    use crate::lexicon::Tag::{Neg, Pro, Prog, Who, Yet};
    prev.is_some_and(|u| {
        matches!(u.tag, Some(Pro | Who | Neg | Yet | Prog)) || matches!(u.en.as_str(), "don't" | "will" | "about to" | "can't")
    })
}

fn render(units: &[Unit]) -> String {
    let mut out: Vec<String> = Vec::new();
    for u in units {
        if u.en.is_empty() {
            // Dropped particle: keep its punctuation on the previous word.
            let punct = format!("{}{}", u.lead, u.trail);
            match out.last_mut() {
                Some(prev) => prev.push_str(&punct),
                None if !punct.is_empty() => out.push(punct),
                None => {}
            }
        } else {
            out.push(format!("{}{}{}", u.lead, u.en, u.trail));
        }
    }
    out.join(" ")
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
        // A Vietnamese word not in the lexicon stays Vietnamese, with its marks.
        let t = translate("ddi awn phowr");
        assert!(t.text.ends_with("phở"), "{}", t.text);
        assert_eq!(t.unknown, vec!["phở".to_string()]);
        // Foreign words that Telex would mangle stay as typed.
        assert!(translate("ddi noob").text.ends_with("noob"));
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
    fn light_grammar() {
        for (typed, want) in [
            // thing + attribute
            ("mauf thaaps", "low HP"),
            ("truj yeeus", "weak tower"),
            ("ddichj yeeus", "enemy weak"),
            // possession
            ("ddoof cuar tooi", "my items"),
            ("nhaf minhf", "my base"),
            ("vangf cuar ddichj", "enemy's gold"),
            // object pronouns
            ("gieets nos", "kill them"),
            ("ddi vowis tooi", "go with me"),
            // đang
            ("nos ddang ddeens", "they're coming"),
            ("ddichj ddang ddaayr truj", "enemy pushing tower"),
            // pronoun + state
            ("tooi meetj", "I'm tired"),
            ("tooi khoong sawnx sangf", "I'm not ready"),
            // không / chưa
            ("tooi khoong ddi", "I don't go"),
            ("mn ddi", "everyone go"),
            ("ddungwf ddi", "don't go"),
            ("chayj ddi", "run"),
            ("laays ddoof ddi", "take items"),
            ("khoong an toanf", "not safe"),
            ("xong chuwa", "done yet?"),
            ("chuwa xong", "not done yet"),
            ("chuwa ddeens", "not coming yet"),
            ("ddi khoong", "go?"),
            ("banj cos ddi khoong", "you go?"),
            ("dc ko?", "ok?"),
            // where and question words
            ("ddichj owr ddaau", "where is enemy?"),
            ("mayf ddaau", "where are you?"),
            ("ddi ddaau", "go where?"),
            ("sao vaayj", "why?"),
            ("cuwus tooi vowis", "help me"),
            ("ddoongf ddooij cuar banj ddaau", "where is your teammate?"),
            ("banj ddaau rooif", "where are you?"),
            ("cos ai ddi baron khoong", "anyone go baron?"),
            ("tooi heets maus rooif", "I'm out of HP already"),
            ("ok, ddi thooi", "ok, let's go"),
            ("bo ddang thu hepj", "zone shrinking"),
            // across punctuation, rules stay inside their clause
            ("cawnr thaanj, mauf thaaps", "careful, low HP"),
            ("ddi khoong, nhanh leen", "go, hurry"),
        ] {
            assert_eq!(en(typed), want, "{typed}");
        }
    }

    #[test]
    fn grammar_leaves_english_sentences_alone() {
        assert_eq!(en("where are you"), "where are you");
        assert_eq!(en("I am not ready"), "I am not ready");
    }

    #[test]
    fn game_words_win_while_that_game_is_in_front() {
        let pubg = crate::games::by_id("pubg");
        assert_eq!(en("cuwus tooi"), "help me");
        assert_eq!(translate_for("cuwus tooi", pubg).text, "revive me");
        assert_eq!(translate_for("cuwus nos", pubg).text, "revive them", "grammar still applies");
        assert_eq!(translate_for("ddi rwngf ddi", pubg).text, "go jungle", "base words still work");
        let skribbl = crate::games::by_id("skribbl");
        assert!(!translate("ddoans ddi").unknown.is_empty());
        assert_eq!(translate_for("ddoans ddi", skribbl).text, "guess");
        assert_eq!(translate_for("gowij ys ddi", skribbl).text, "hint");
        let lol = crate::games::by_id("lol");
        assert_eq!(translate_for("roongf", lol).text, "drake");
    }

    #[test]
    fn empty_input() {
        let t = translate("");
        assert_eq!((t.source.as_str(), t.text.as_str(), t.unknown.len()), ("", "", 0));
        assert_eq!(en("nhes"), "");
    }

    fn complete(typed: &str) -> bool {
        translate(typed).complete
    }

    #[test]
    fn word_by_word_is_not_a_complete_translation() {
        // Every word is known, but nothing proves the order or grammar.
        for typed in ["tooi muoons ddi rwngf", "tooi muoons mua ddoof", "muoons khoong ddi", "ko dc", "mua ddoof rooif ddi rwngf"] {
            assert!(!complete(typed), "{typed} -> {}", en(typed));
        }
    }

    #[test]
    fn unknown_words_are_never_complete() {
        assert!(!complete("ddi xyzw"));
        assert!(!complete("ddi awn phowr"));
        assert!(!complete("gg, xyzw"), "one bad clause is enough");
    }

    #[test]
    fn single_phrases_and_game_words_are_complete() {
        for typed in ["gom laij", "cuu toi", "ve nha", "gg wp", "farm ddi", "15 phuts", "ok, ddi thooi", "ddoof cuar tooi", "cuwus tooi vowis", "ddowij tooi nhes!", "banj owr ddaau vaayj"] {
            assert!(complete(typed), "{typed} -> {}", en(typed));
        }
        let pubg = crate::games::by_id("pubg");
        assert!(translate_for("cuwus tooi", pubg).complete);
        let skribbl = crate::games::by_id("skribbl");
        assert!(translate_for("ddoans ddi", skribbl).complete);
    }

    #[test]
    fn longer_sentences_go_to_the_ai_even_when_a_rule_matched() {
        // The grammar still shapes the preview, but only the AI may send them.
        for typed in [
            "ddi rwngf ddi",
            "ddi rwngf",
            "maus thaaps",
            "gieets nos",
            "ddi vowis tooi",
            "nos ddang ddeens",
            "tooi meetj",
            "tooi khoong sawnx sangf",
            "tooi khoong ddi",
            "khoong an toanf",
            "xong chuwa",
            "chuwa xong",
            "banj cos ddi khoong",
            "laays ddoof ddi",
            "mn ddi",
            "banj chowi tuwowngs gif",
            "mooij nguwowif gom laij mid",
        ] {
            assert!(!complete(typed), "{typed} -> {}", en(typed));
        }
    }

    #[test]
    fn english_sentences_are_complete() {
        for typed in ["I did", "where are you", "you may go", "gg"] {
            assert!(complete(typed), "{typed}");
        }
    }

    #[test]
    fn two_phrases_are_never_complete() {
        assert!(!complete("cawnr thaanj, mauf thaaps"), "two phrases: the AI decides");
        assert!(!complete("mauf thaaps, tooi muoons ddi rwngf"));
        assert!(complete("cawnr thaanj!"), "one phrase with its punctuation");
    }

    #[test]
    fn vni_sentences_translate_like_telex() {
        let vni = translate_with("to6i d9ang ba65n", None, telex::Method::Vni);
        let tx = translate("tooi ddang baanj");
        assert_eq!(vni.source, "tôi đang bận");
        assert_eq!(vni.text, tx.text);
        assert_eq!(translate_with("15 phu1t", None, telex::Method::Vni).source, "15 phút");
    }
}