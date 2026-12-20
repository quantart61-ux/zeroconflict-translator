//! Backend access to the shared UI dictionaries (tray labels, tooltips).
//! Single source of truth: `src/i18n/*.json`, embedded at compile time.

use crate::core::settings::UiLang;
use serde_json::Value;
use std::sync::LazyLock;

static VI: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../src/i18n/vi.json")).expect("valid vi.json"));
static EN: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../src/i18n/en.json")).expect("valid en.json"));

/// Look up a dotted key (`tray.pause`); falls back to Vietnamese, then the key.
pub fn t(lang: UiLang, key: &str) -> String {
    let pointer = format!("/{}", key.replace('.', "/"));
    let primary = match lang {
        UiLang::Vi => &*VI,
        UiLang::En => &*EN,
    };
    primary
        .pointer(&pointer)
        .or_else(|| VI.pointer(&pointer))
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| key.to_string())
}

/// Words for an error code (same keys as the UI's `errorMessage`, without the
/// cases that format a time). Used where no webview shows the error, such as
/// the direct-typing preview.
pub fn error_text(lang: UiLang, code: &str, detail: Option<&str>) -> String {
    if code == "provider_error"
        && let Some(d) = detail
    {
        let key = format!("errors.provider.{d}");
        let specific = t(lang, &key);
        if specific != key {
            return specific;
        }
    }
    let key = format!("errors.{code}");
    let text = t(lang, &key);
    let text = if text == key { t(lang, "errors.unknown") } else { text };
    let text = text.replace("{code}", &detail.unwrap_or("unknown").to_uppercase());
    // A placeholder we cannot fill reads worse than a short sentence.
    match text.split_once('{') {
        Some((head, _)) => head.trim_end_matches([' ', '(', ':', '·']).to_string(),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_text_reads_like_the_ui() {
        assert_eq!(error_text(UiLang::En, "no_such_code", None), t(UiLang::En, "errors.unknown"));
        let p = error_text(UiLang::Vi, "provider_error", Some("x9"));
        assert!(p.contains("X9") && !p.contains('{'), "{p}");
        for code in ["timeout", "network_error", "missing_api_key", "rate_limited", "quota_exhausted", "sensitive_blocked"] {
            let s = error_text(UiLang::Vi, code, None);
            assert!(!s.is_empty() && !s.contains('{') && s != t(UiLang::Vi, "errors.unknown"), "{code}: {s}");
        }
    }

    fn keys(v: &Value, prefix: &str, out: &mut Vec<String>) {
        if let Value::Object(m) = v {
            for (k, child) in m {
                let p = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                if child.is_object() {
                    keys(child, &p, out);
                } else {
                    out.push(p);
                }
            }
        }
    }

    #[test]
    fn dictionaries_have_identical_keys() {
        let (mut a, mut b) = (Vec::new(), Vec::new());
        keys(&VI, "", &mut a);
        keys(&EN, "", &mut b);
        a.sort();
        b.sort();
        assert_eq!(a, b);
    }

    #[test]
    fn lookup_and_fallback() {
        assert_eq!(t(UiLang::Vi, "tray.quit"), "Thoát");
        assert_eq!(t(UiLang::En, "tray.quit"), "Quit");
        assert_eq!(t(UiLang::En, "no.such.key"), "no.such.key");
    }
}
