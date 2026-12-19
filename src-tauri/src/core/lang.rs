//! Phase-1 language model.

use serde::{Deserialize, Serialize};

/// Supported Phase-1 languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Lang {
    #[serde(rename = "vi")]
    Vi,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "zh-TW")]
    ZhTw,
    #[serde(rename = "ko")]
    Ko,
}

impl Lang {
    /// Canonical order used for Tab cycling and menus.
    pub const ALL: [Lang; 5] = [Lang::ZhCn, Lang::ZhTw, Lang::Ko, Lang::En, Lang::Vi];

    /// BCP-47-ish code used in settings and IPC.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Vi => "vi",
            Lang::En => "en",
            Lang::ZhCn => "zh-CN",
            Lang::ZhTw => "zh-TW",
            Lang::Ko => "ko",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        match code.trim() {
            c if c.eq_ignore_ascii_case("vi") => Some(Lang::Vi),
            c if c.eq_ignore_ascii_case("en") => Some(Lang::En),
            c if c.eq_ignore_ascii_case("zh-CN") || c.eq_ignore_ascii_case("zh") => Some(Lang::ZhCn),
            c if c.eq_ignore_ascii_case("zh-TW") => Some(Lang::ZhTw),
            c if c.eq_ignore_ascii_case("ko") => Some(Lang::Ko),
            _ => None,
        }
    }

    /// Uppercase badge label, e.g. `ZH-CN`.
    pub fn badge(self) -> &'static str {
        match self {
            Lang::Vi => "VI",
            Lang::En => "EN",
            Lang::ZhCn => "ZH-CN",
            Lang::ZhTw => "ZH-TW",
            Lang::Ko => "KO",
        }
    }

    /// English name used inside LLM prompts.
    pub fn english_name(self) -> &'static str {
        match self {
            Lang::Vi => "Vietnamese",
            Lang::En => "English",
            Lang::ZhCn => "Simplified Chinese",
            Lang::ZhTw => "Traditional Chinese",
            Lang::Ko => "Korean",
        }
    }

    /// True when both languages are Chinese variants.
    pub fn is_chinese(self) -> bool {
        matches!(self, Lang::ZhCn | Lang::ZhTw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_roundtrip() {
        for l in Lang::ALL {
            assert_eq!(Lang::from_code(l.code()), Some(l));
        }
        assert_eq!(Lang::from_code("zh"), Some(Lang::ZhCn));
        assert_eq!(Lang::from_code("fr"), None);
    }

    #[test]
    fn serde_uses_codes() {
        assert_eq!(serde_json::to_string(&Lang::ZhTw).unwrap(), "\"zh-TW\"");
        let l: Lang = serde_json::from_str("\"ko\"").unwrap();
        assert_eq!(l, Lang::Ko);
    }
}
