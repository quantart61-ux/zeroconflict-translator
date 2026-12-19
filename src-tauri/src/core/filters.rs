//! Noise & sensitive-content filters run before any network call.

use crate::security::secret_filter::{SensitiveKind, detect_sensitive};
use regex::Regex;
use std::sync::LazyLock;

/// Hard upper bound for any text sent to a provider.
pub const MAX_TEXT_CHARS: usize = 500;
pub const MIN_TEXT_CHARS: usize = 2;

/// Why a text is skipped (never logged together with the text itself).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    Empty,
    TooShort,
    TooLong,
    UrlOnly,
    EmailOnly,
    NoLetters,
    Slang,
    Sensitive(SensitiveKind),
}

/// Universal game slang that never needs translating.
const SLANG: &[&str] = &[
    "gg", "wp", "glhf", "afk", "brb", "ez", "ok", "k", "lol", "ty", "thx", "np", "nt", "ns",
    "mb", "gj", "ggwp", "gl", "hf",
];

/// Text that is only a link. Any `scheme://...` or `www.` form; bare domains only
/// for a fixed list of common TLDs. Deliberately not "any 2+ letters": that would
/// also swallow chat like `gg.ez` or `lol.wtf`.
static URL_ONLY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)^(?:[a-z][a-z0-9+.\-]*://|www\.)\S+$",
        r"|^[a-z0-9-]+(?:\.[a-z0-9-]+)*\.",
        r"(?:com|net|org|io|gg|vn|cn|kr|tw|jp|me|tv|co|app|dev|xyz|shop|store|site|online|info|biz",
        r"|ru|de|uk|fr|eu|us|ly|to|link|live|tech|ai|cc|ws)(?:/\S*)?$",
    ))
    .expect("valid url regex")
});

static EMAIL_ONLY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[^\s@]+@[^\s@]+\.[^\s@]+$").expect("valid email regex"));

fn is_all_slang(text: &str) -> bool {
    let tokens: Vec<String> = text
        .split(|c: char| c.is_whitespace() || c.is_ascii_punctuation())
        .filter(|t| !t.is_empty())
        .map(|t| t.to_lowercase())
        .collect();
    !tokens.is_empty()
        && tokens
            .iter()
            .all(|t| SLANG.contains(&t.as_str()) || t.chars().all(|c| c.is_ascii_digit()))
}

/// Filter applied to the (already sanitized) text.
///
/// `max_chars` comes from settings and is clamped to [`MAX_TEXT_CHARS`].
pub fn check_text(text: &str, max_chars: usize) -> Result<(), SkipReason> {
    let max_chars = max_chars.clamp(MIN_TEXT_CHARS, MAX_TEXT_CHARS);
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(SkipReason::Empty);
    }
    let len = trimmed.chars().count();
    if len < MIN_TEXT_CHARS {
        return Err(SkipReason::TooShort);
    }
    if len > max_chars {
        return Err(SkipReason::TooLong);
    }
    if let Some(kind) = detect_sensitive(trimmed) {
        return Err(SkipReason::Sensitive(kind));
    }
    if URL_ONLY.is_match(trimmed) {
        return Err(SkipReason::UrlOnly);
    }
    if EMAIL_ONLY.is_match(trimmed) {
        return Err(SkipReason::EmailOnly);
    }
    if !trimmed.chars().any(char::is_alphabetic) {
        return Err(SkipReason::NoLetters);
    }
    if is_all_slang(trimmed) {
        return Err(SkipReason::Slang);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_normal_chat() {
        assert_eq!(check_text("你们在哪里", 500), Ok(()));
        assert_eq!(check_text("go mid now please", 500), Ok(()));
        assert_eq!(check_text("안녕하세요", 500), Ok(()));
    }

    #[test]
    fn length_limits() {
        assert_eq!(check_text("", 500), Err(SkipReason::Empty));
        assert_eq!(check_text("   ", 500), Err(SkipReason::Empty));
        assert_eq!(check_text("a", 500), Err(SkipReason::TooShort));
        let long = "a".repeat(501);
        assert_eq!(check_text(&long, 500), Err(SkipReason::TooLong));
        // Settings can lower but never raise the cap.
        assert_eq!(check_text(&"ab ".repeat(40), 100), Err(SkipReason::TooLong));
        assert_eq!(check_text(&long, 10_000), Err(SkipReason::TooLong));
    }

    #[test]
    fn urls_and_emails() {
        assert_eq!(check_text("https://example.com/a?b=c", 500), Err(SkipReason::UrlOnly));
        assert_eq!(check_text("www.example.org", 500), Err(SkipReason::UrlOnly));
        assert_eq!(check_text("discord.gg/abc", 500), Err(SkipReason::UrlOnly));
        assert_eq!(check_text("someone@example.com", 500), Err(SkipReason::EmailOnly));
        for u in ["ftp://example.com/secret", "wss://h.example/x", "example.xyz", "shop.example.shop/p/1", "bit.ly/abc"] {
            assert_eq!(check_text(u, 500), Err(SkipReason::UrlOnly), "{u}");
        }
        // Chat that only looks like a domain is still translated.
        assert_ne!(check_text("gg.ez noob", 500), Err(SkipReason::UrlOnly));
    }

    #[test]
    fn no_letters() {
        assert_eq!(check_text("12345", 500), Err(SkipReason::NoLetters));
        assert_eq!(check_text("!!! ???", 500), Err(SkipReason::NoLetters));
        assert_eq!(check_text("😂😂🔥", 500), Err(SkipReason::NoLetters));
    }

    #[test]
    fn slang_allowlist() {
        assert_eq!(check_text("gg", 500), Err(SkipReason::Slang));
        assert_eq!(check_text("GG WP", 500), Err(SkipReason::Slang));
        assert_eq!(check_text("glhf!", 500), Err(SkipReason::Slang));
        assert_eq!(check_text("brb 5", 500), Err(SkipReason::Slang));
        assert_eq!(check_text("gg team, nice", 500), Ok(()));
    }

    #[test]
    fn secrets_are_skipped() {
        assert!(matches!(
            check_text("sk-proj-abcdefghijklmnopqrstuvwxyz123456", 500),
            Err(SkipReason::Sensitive(_))
        ));
        assert!(matches!(
            check_text("4111 1111 1111 1111", 500),
            Err(SkipReason::Sensitive(_))
        ));
    }
}
