//! Fast tier of the Quick-Input bar: an instant, offline translation from the
//! built-in game-chat lexicon (`ime-core`), shown while the user types.
//!
//! - Runs on every key press, under a millisecond, no network.
//! - Only Vietnamese -> English for now (the only lexicon there is).
//! - When every word is known, Enter sends exactly the sentence shown, without
//!   calling any API. When a word is unknown, Enter uses the API as before.
//!   Shift+Enter always uses the API.

use crate::core::lang::Lang;
use ime_core::games::Game;
use serde::Serialize;

/// Longest text the fast tier looks at (the bar holds 500 characters).
const MAX_CHARS: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FastView {
    /// The English sentence Enter would send.
    pub text: String,
    /// Words the lexicon does not know (as the user typed them).
    pub unknown: Vec<String>,
    /// Every word was understood: Enter sends `text` with no API call.
    pub complete: bool,
    /// Name of the game whose own words were used, if any.
    pub game: Option<String>,
}

/// True when the fast tier can translate this language pair.
pub fn supports(native: Lang, target: Lang) -> bool {
    native == Lang::Vi && target == Lang::En
}

/// The fast translation of `text`, or `None` when the tier is off, the pair is
/// not supported, or there is nothing to show.
/// `game` is the profile of the window behind the bar: its own words win.
pub fn view(text: &str, native: Lang, target: Lang, enabled: bool, game: Option<&'static Game>) -> Option<FastView> {
    if !enabled || !supports(native, target) {
        return None;
    }
    let text = text.trim();
    if text.is_empty() || text.chars().count() > MAX_CHARS {
        return None;
    }
    let t = ime_core::translate::translate_for(text, game);
    let complete = t.unknown.is_empty() && !t.text.trim().is_empty();
    Some(FastView { text: t.text, unknown: t.unknown, complete, game: game.map(|g| g.name.clone()) })
}

/// Parse the lexicon and game profiles now, so the first key press is instant.
pub fn warm() {
    ime_core::lexicon::warm();
    ime_core::games::warm();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en(text: &str) -> Option<FastView> {
        view(text, Lang::Vi, Lang::En, true, None)
    }

    #[test]
    fn the_game_behind_the_bar_adds_its_words() {
        let pubg = ime_core::games::by_id("pubg");
        let v = view("cứu tôi", Lang::Vi, Lang::En, true, pubg).unwrap();
        assert_eq!((v.text.as_str(), v.game.as_deref()), ("revive me", Some("PUBG")));
        assert_eq!(en("cứu tôi").unwrap().game, None);
    }

    #[test]
    fn telex_plain_and_accented_input_all_work() {
        // Raw Telex (no Vietnamese keyboard), no diacritics, and text already
        // composed by the Windows Vietnamese IME.
        for typed in ["ddi rwngf ddi", "di rung di", "đi rừng đi"] {
            let v = en(typed).unwrap();
            assert_eq!(v.text, "go jungle", "{typed}");
            assert!(v.complete);
        }
        assert_eq!(en("cẩn thận, địch ở bụi").unwrap().text, "careful, enemy at bush");
    }

    #[test]
    fn unknown_words_are_not_complete() {
        let v = en("đi xyzzy").unwrap();
        assert!(!v.complete);
        assert_eq!(v.unknown, vec!["xyzzy".to_string()]);
    }

    #[test]
    fn english_typed_in_the_bar_stays_english() {
        let v = en("i did").unwrap();
        assert_eq!(v.text, "i did");
        assert!(v.complete);
    }

    #[test]
    fn off_unsupported_or_empty_gives_nothing() {
        assert!(view("đi", Lang::Vi, Lang::En, false, None).is_none());
        assert!(view("đi", Lang::Vi, Lang::Ko, true, None).is_none());
        assert!(view("go", Lang::En, Lang::Vi, true, None).is_none());
        assert!(en("   ").is_none());
        assert!(en(&"a ".repeat(400)).is_none());
    }

    #[test]
    fn only_particles_is_not_complete() {
        // "nhé" alone translates to nothing: never send an empty message.
        assert!(!en("nhé").unwrap().complete);
    }
}
