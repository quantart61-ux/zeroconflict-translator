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

#[cfg(test)]
mod tests {
    use super::*;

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
