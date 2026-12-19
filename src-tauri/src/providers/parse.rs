//! Response cleanup + HTTP status -> typed error mapping.

use super::TranslationError;
use crate::security::sanitizer::{sanitize_text, strip_source_tags};

const PREFIXES: &[&str] = &[
    "translation:", "translated text:", "translated:", "output:", "bản dịch:", "dịch:", "译文：",
    "译文:", "翻译：", "翻译:", "翻譯：", "翻譯:", "번역:",
];

const QUOTE_PAIRS: &[(char, char)] = &[
    ('"', '"'),
    ('\'', '\''),
    ('“', '”'),
    ('‘', '’'),
    ('「', '」'),
    ('『', '』'),
    ('«', '»'),
    ('`', '`'),
];

/// Remove LLM noise: code fences, echoed delimiters, "Translation:" prefixes,
/// wrapping quotes; then sanitize invisible characters.
pub fn clean_output(raw: &str) -> String {
    // Invisible characters first: a trailing zero-width space must not hide a quote pair.
    let mut s = sanitize_text(raw);

    if s.starts_with("```") {
        s = s.trim_start_matches('`').to_string();
        // Drop an optional language tag on the first line.
        if let Some(pos) = s.find('\n') {
            let first = &s[..pos];
            if !first.trim().is_empty() && first.trim().chars().all(|c| c.is_ascii_alphanumeric()) {
                s = s[pos + 1..].to_string();
            }
        }
        s = s.trim_end().trim_end_matches('`').to_string();
    }

    // Echoed delimiters, any case/spacing/bracket variant.
    s = strip_source_tags(&s).trim().to_string();

    let lower = s.to_lowercase();
    for p in PREFIXES {
        if lower.starts_with(p) {
            // `p` is ASCII/known-width: slice by its char count on the original.
            let cut: usize = s.chars().take(p.chars().count()).map(char::len_utf8).sum();
            s = s[cut..].trim_start().to_string();
            break;
        }
    }

    for _ in 0..2 {
        let t = s.trim();
        let mut chars = t.chars();
        let (Some(first), Some(last)) = (chars.next(), chars.next_back()) else { break };
        if QUOTE_PAIRS.iter().any(|(o, c)| *o == first && *c == last) && t.chars().count() >= 2 {
            let inner: String = t.chars().skip(1).take(t.chars().count() - 2).collect();
            // Only strip when the quote char does not also appear inside (e.g. `"a" and "b"`).
            if !inner.contains(first) && !inner.contains(last) {
                s = inner;
                continue;
            }
        }
        break;
    }

    sanitize_text(&s)
}

/// Map an HTTP status (+ a tiny, never-displayed body hint) to a typed error.
pub fn map_status(status: u16, body_hint: &str) -> TranslationError {
    match status {
        401 | 403 => TranslationError::InvalidApiKey,
        429 | 456 => TranslationError::RateLimited,
        400 if body_hint.contains("API_KEY_INVALID") || body_hint.contains("API key not valid") => {
            TranslationError::InvalidApiKey
        }
        404 => TranslationError::InvalidConfig("model_or_endpoint_not_found".into()),
        408 | 504 => TranslationError::Timeout,
        _ => TranslationError::ProviderError(format!("http_{status}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_quotes_and_whitespace() {
        assert_eq!(clean_output("  \"Xin chào\"  \n"), "Xin chào");
        assert_eq!(clean_output("“你好”"), "你好");
        assert_eq!(clean_output("「快来」"), "快来");
        assert_eq!(clean_output("'\"nested\"'"), "nested");
        assert_eq!(clean_output("\"a\" and \"b\""), "\"a\" and \"b\"");
    }

    #[test]
    fn strips_prefixes_fences_and_tags() {
        assert_eq!(clean_output("Translation: Go mid"), "Go mid");
        assert_eq!(clean_output("Bản dịch: đi mid"), "đi mid");
        assert_eq!(clean_output("```text\n去中路\n```"), "去中路");
        assert_eq!(clean_output("<source_text>\n안녕\n</source_text>"), "안녕");
        assert_eq!(clean_output("ok\u{200B}e"), "oke");
    }

    #[test]
    fn maps_statuses() {
        assert_eq!(map_status(401, ""), TranslationError::InvalidApiKey);
        assert_eq!(map_status(403, ""), TranslationError::InvalidApiKey);
        assert_eq!(map_status(429, ""), TranslationError::RateLimited);
        assert_eq!(map_status(456, ""), TranslationError::RateLimited);
        assert_eq!(map_status(400, "reason: API_KEY_INVALID"), TranslationError::InvalidApiKey);
        assert_eq!(map_status(500, "secret token xyz"), TranslationError::ProviderError("http_500".into()));
        // Raw body never leaks into the error.
        assert!(!format!("{:?}", map_status(500, "secret token xyz")).contains("secret"));
    }
}
