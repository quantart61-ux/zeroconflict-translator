//! Backend access to the shared UI dictionaries (tray labels, tooltips).
//! Single source of truth: `src/i18n/*.json`, embedded at compile time.

use crate::core::settings::UiLang;
use serde_json::Value;
use std::sync::LazyLock;

macro_rules! dictionary {
    ($name:ident, $file:literal) => {
        static $name: LazyLock<Value> = LazyLock::new(|| {
            serde_json::from_str(include_str!(concat!("../../src/i18n/", $file, ".json"))).expect($file)
        });
    };
}

dictionary!(VI, "vi");
dictionary!(EN, "en");
dictionary!(ZH_CN, "zh-CN");
dictionary!(ZH_TW, "zh-TW");
dictionary!(KO, "ko");
dictionary!(JA, "ja");
dictionary!(TH, "th");
dictionary!(ID, "id");
dictionary!(RU, "ru");
dictionary!(ES, "es");
dictionary!(PT, "pt");
dictionary!(FR, "fr");
dictionary!(DE, "de");
dictionary!(TR, "tr");
dictionary!(IT, "it");

fn dict(lang: UiLang) -> &'static Value {
    match lang {
        UiLang::Vi => &VI,
        UiLang::En => &EN,
        UiLang::ZhCn => &ZH_CN,
        UiLang::ZhTw => &ZH_TW,
        UiLang::Ko => &KO,
        UiLang::Ja => &JA,
        UiLang::Th => &TH,
        UiLang::Id => &ID,
        UiLang::Ru => &RU,
        UiLang::Es => &ES,
        UiLang::Pt => &PT,
        UiLang::Fr => &FR,
        UiLang::De => &DE,
        UiLang::Tr => &TR,
        UiLang::It => &IT,
    }
}

/// Look up a dotted key (`tray.pause`); falls back to Vietnamese, then the key.
pub fn t(lang: UiLang, key: &str) -> String {
    let pointer = format!("/{}", key.replace('.', "/"));
    let primary = dict(lang);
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

    fn placeholders(s: &str) -> Vec<&str> {
        let mut out: Vec<&str> = s.split('{').skip(1).filter_map(|p| p.split_once('}').map(|(n, _)| n)).collect();
        out.sort();
        out
    }

    /// Every dictionary has exactly the Vietnamese keys, no empty text, and
    /// the same `{placeholders}` in each string.
    #[test]
    fn dictionaries_have_identical_keys() {
        let mut want = Vec::new();
        keys(&VI, "", &mut want);
        want.sort();
        for lang in UiLang::ALL.into_iter().skip(1) {
            let mut got = Vec::new();
            keys(dict(lang), "", &mut got);
            got.sort();
            assert_eq!(got, want, "{lang:?} keys differ from vi");
            for k in &want {
                let (a, b) = (t(UiLang::Vi, k), t(lang, k));
                assert!(!b.trim().is_empty(), "{lang:?} {k} is empty");
                assert_eq!(placeholders(&a), placeholders(&b), "{lang:?} {k} placeholders");
            }
        }
    }

    /// A dictionary that is mostly English copied over was never translated.
    /// Only product names, codes and model names may stay the same.
    #[test]
    fn dictionaries_are_translated() {
        let mut all = Vec::new();
        keys(&VI, "", &mut all);
        for lang in UiLang::ALL.into_iter().filter(|l| *l != UiLang::En) {
            let same: Vec<&String> = all.iter().filter(|k| !k.starts_with("langs.") && t(lang, k) == t(UiLang::En, k)).collect();
            assert!(same.len() * 100 < all.len() * 6, "{lang:?}: {} strings still English: {same:?}", same.len());
        }
    }

    #[test]
    fn lookup_and_fallback() {
        assert_eq!(t(UiLang::Vi, "tray.quit"), "Thoát");
        assert_eq!(t(UiLang::En, "tray.quit"), "Quit");
        assert_eq!(t(UiLang::ZhCn, "tray.quit"), "退出");
        assert_eq!(t(UiLang::ZhTw, "tray.quit"), "結束");
        assert_eq!(t(UiLang::Ko, "tray.quit"), "종료");
        assert_eq!(t(UiLang::En, "no.such.key"), "no.such.key");
    }
}
