//! Chat Prefix Cleaner: strips leading timestamps and a single short sender prefix.

use regex::Regex;
use std::sync::LazyLock;

/// `[21:05]`, `[21:05:33]`, `(10:22 PM)`, `21:05` followed by whitespace.
static TIMESTAMP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:[\[(]\s*\d{1,2}:\d{2}(?::\d{2})?\s*(?i:[ap]\.?m\.?)?\s*[\])]|\d{1,2}:\d{2}(?::\d{2})?\s+)\s*")
        .expect("valid timestamp regex")
});

/// Optional short channel tag + sender name (no spaces, <= 24 chars) + `:` / `：`.
static SENDER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:[\[(][^\])\n]{1,12}[\])]\s*)?([^\s:：\[\]()]{1,24})\s?[:：]\s*(\S[\s\S]*)$")
        .expect("valid sender regex")
});

/// Any URI scheme (`https://`, `ftp://`, `ws://`, `file://`...): never a sender name.
static URI_SCHEME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z][A-Za-z0-9+.\-]*://").expect("valid scheme regex"));

/// Common label words that are NOT sender names (`Note: wait` stays intact).
/// (Single tokens only: the sender pattern never contains spaces.)
const LABEL_WORDS: &[&str] = &[
    "note", "nb", "ps", "edit", "update", "tip", "btw", "fyi", "re", "q", "a", "question",
    "answer", "warning", "todo", "info", "error", "http", "https", "mailto",
];

/// Strip chat noise from the beginning of a copied line.
///
/// Returns the original text when stripping would leave nothing.
pub fn clean_chat_prefix(text: &str) -> String {
    let mut rest = text.trim();

    if let Some(m) = TIMESTAMP.find(rest) {
        let after = rest[m.end()..].trim_start();
        if !after.is_empty() {
            rest = after;
        }
    }

    if URI_SCHEME.is_match(rest) {
        return rest.to_string();
    }
    if let Some(caps) = SENDER.captures(rest) {
        let sender = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
        let content = caps.get(2).map(|m| m.as_str().trim()).unwrap_or_default();
        let is_label = LABEL_WORDS.iter().any(|w| sender.eq_ignore_ascii_case(w));
        // A sender with a digit-only name is likely a time/score ("3: 2"), keep it.
        let digits_only = sender.chars().all(|c| c.is_ascii_digit());
        if !is_label && !digits_only && !content.is_empty() {
            rest = content;
        }
    }

    rest.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_timestamp_and_sender() {
        assert_eq!(clean_chat_prefix("[21:05] PlayerOne: ni hao"), "ni hao");
        assert_eq!(clean_chat_prefix("(10:22 PM) Player_123: 你好"), "你好");
        assert_eq!(clean_chat_prefix("[21:05:33] 김철수: 안녕"), "안녕");
        assert_eq!(clean_chat_prefix("Player_123: go mid"), "go mid");
        assert_eq!(clean_chat_prefix("[All] Player_123: gg wp"), "gg wp");
        assert_eq!(clean_chat_prefix("玩家：快来"), "快来");
    }

    #[test]
    fn keeps_normal_sentences() {
        assert_eq!(clean_chat_prefix("Note: wait"), "Note: wait");
        assert_eq!(clean_chat_prefix("hello there"), "hello there");
        assert_eq!(clean_chat_prefix("score 3: 2"), "score 3: 2");
        assert_eq!(clean_chat_prefix("https://example.com"), "https://example.com");
        for url in ["ftp://example.com/secret", "ws://host:9000/x", "wss://h/x", "file:///C:/x.txt"] {
            assert_eq!(clean_chat_prefix(url), url);
        }
        assert_eq!(clean_chat_prefix("[21:05] ftp://example.com/x"), "ftp://example.com/x");
    }

    #[test]
    fn keeps_text_when_nothing_follows() {
        assert_eq!(clean_chat_prefix("[21:05]"), "[21:05]");
        assert_eq!(clean_chat_prefix("PlayerOne:"), "PlayerOne:");
        assert_eq!(clean_chat_prefix("[21:05] PlayerOne:"), "PlayerOne:");
    }
}
