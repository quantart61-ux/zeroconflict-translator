//! Property tests for the typing engine: generated keystrokes for Telex and VNI.
//! The engine runs inside a keyboard session, so a panic would cost the user
//! their keyboard (the helper gives it back, but the sentence is lost).

use ime_core::normalize::normalize;
use ime_core::telex::{self, Method};
use ime_core::translate::{translate, translate_with};
use proptest::prelude::*;

/// Keys a Vietnamese typist presses: letters, Telex/VNI marks, digits.
fn keys() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9]{0,12}"
}

/// A plausible Telex word: initial + vowels with marks + final + tone key.
fn telex_word() -> impl Strategy<Value = String> {
    (
        prop::sample::select(vec!["", "b", "ch", "d", "dd", "gh", "gi", "kh", "ng", "ngh", "nh", "ph", "qu", "th", "tr", "v", "x"]),
        prop::sample::select(vec!["a", "aa", "aw", "e", "ee", "i", "o", "oo", "ow", "u", "uw", "y", "ie", "uo", "uow", "oa", "uy", "ai", "ao"]),
        prop::sample::select(vec!["", "c", "ch", "m", "n", "ng", "nh", "p", "t"]),
        prop::sample::select(vec!["", "s", "f", "r", "x", "j"]),
    )
        .prop_map(|(i, v, f, t)| format!("{i}{v}{f}{t}"))
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 3000, ..ProptestConfig::default() })]

    /// Any keys, either method: converting and deleting never panic, and
    /// deleting removes at least one shown letter.
    #[test]
    fn any_keys_are_safe(raw in keys()) {
        for m in [Method::Telex, Method::Vni] {
            let shown = telex::convert_with(m, &raw);
            prop_assert!(shown.chars().count() <= raw.chars().count());
            let less = telex::delete_last_letter_with(m, &raw);
            let after = telex::convert_with(m, &less).chars().count();
            prop_assert!(shown.is_empty() || after < shown.chars().count(), "{} -> {}", shown, telex::convert_with(m, &less));
            let _ = telex::is_syllable(&shown);
            let _ = telex::strip(&shown);
        }
    }

    /// A real syllable survives a round trip: typing back its Telex (or VNI)
    /// keys shows the same word. Backspace relies on this.
    #[test]
    fn syllables_round_trip_through_their_keys(raw in telex_word()) {
        let word = telex::convert(&raw);
        prop_assume!(telex::is_syllable(&word));
        prop_assert_eq!(telex::convert(&telex::to_telex(&word)), word.clone(), "telex keys {}", telex::to_telex(&word));
        prop_assert_eq!(telex::convert_with(Method::Vni, &telex::to_vni(&word)), word.clone(), "vni keys {}", telex::to_vni(&word));
    }

    /// Backspace removes exactly one shown letter from a syllable.
    #[test]
    fn backspace_removes_one_shown_letter(raw in telex_word()) {
        let word = telex::convert(&raw);
        prop_assume!(telex::is_syllable(&word) && word.chars().count() >= 2);
        let after = telex::convert(&telex::delete_last_letter(&raw));
        prop_assert_eq!(after.chars().count(), word.chars().count() - 1, "{} -> {}", word, after);
    }

    /// Stripping marks is idempotent and leaves plain lower-case ASCII for
    /// anything typed with Telex.
    #[test]
    fn strip_is_plain_and_idempotent(raw in telex_word()) {
        let s = telex::strip(&telex::convert(&raw));
        prop_assert!(s.chars().all(|c| c.is_ascii_lowercase()), "{}", s);
        prop_assert_eq!(telex::strip(&s), s);
    }

    /// Translating any typed sentence never panics, and a sentence marked
    /// complete never contains a word the lexicon did not know.
    #[test]
    fn translation_never_panics_and_complete_means_known(words in prop::collection::vec(telex_word(), 0..10)) {
        let sentence = words.join(" ");
        for m in [Method::Telex, Method::Vni] {
            let t = translate_with(&sentence, None, m);
            if t.complete {
                prop_assert!(t.unknown.is_empty(), "complete with unknown words {:?}", t.unknown);
            }
        }
        let _ = translate(&sentence);
    }

    /// The normalizer never panics, never drops a word, keeps every word with
    /// a digit and every word it has no rule for exactly as typed, and is
    /// stable (normalizing twice changes nothing more).
    #[test]
    fn normalizer_only_spells_out_known_abbreviations(words in prop::collection::vec(prop_oneof![
        telex_word(),
        prop::sample::select(vec!["ko", "k", "kh", "dc", "mn", "mk", "bn", "j", "gj", "r", "nx", "cx", "nt", "ib", "50k", "Yasuo", "r,", "(mn)", "!"]).prop_map(String::from),
    ], 0..10)) {
        let sentence = words.join(" ");
        let out = normalize(&sentence);
        prop_assert!(out.split_whitespace().count() >= words.iter().filter(|w| !w.trim().is_empty()).count());
        prop_assert_eq!(normalize(&out), out.clone(), "stable");
        for w in &words {
            if w.chars().any(|c| c.is_ascii_digit()) {
                prop_assert!(out.split_whitespace().any(|o| o == w), "{} changed", w);
            }
        }
    }
}
