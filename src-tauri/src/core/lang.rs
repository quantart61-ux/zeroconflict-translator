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

    /// How people usually type this language on Windows. Direct typing reads
    /// raw keys with a low-level hook, below any Windows input method, so it
    /// only works for a language whose keys the app turns into text itself.
    pub fn input(self) -> LangInput {
        match self {
            Lang::Vi => LangInput::AppConverts,
            Lang::En => LangInput::PlainKeys,
            Lang::ZhCn | Lang::ZhTw | Lang::Ko => LangInput::WindowsIme,
        }
    }

    /// Direct typing needs the app to read the keys itself (Vietnamese
    /// Telex/VNI) and an offline translator for the language (Vietnamese ->
    /// English only for now). Every other language uses the quick bar, which
    /// works with the person's own Windows input method.
    pub fn direct_typing_supported(self) -> bool {
        self.input() == LangInput::AppConverts
    }
}

/// See [`Lang::input`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LangInput {
    /// Letters on a plain keyboard turned into the language by the app
    /// (Vietnamese Telex/VNI). Usually done by Unikey/EVKey outside the app.
    AppConverts,
    /// Plain letters, nothing to convert (English).
    PlainKeys,
    /// A Windows input method with a candidate window (Pinyin, Bopomofo,
    /// Cangjie, Hangul). The app never sees the keys turn into characters.
    WindowsIme,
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
    fn only_vietnamese_has_direct_typing() {
        let yes: Vec<Lang> = Lang::ALL.into_iter().filter(|l| l.direct_typing_supported()).collect();
        assert_eq!(yes, vec![Lang::Vi]);
        assert_eq!(Lang::Ko.input(), LangInput::WindowsIme);
        assert_eq!(Lang::ZhTw.input(), LangInput::WindowsIme);
    }

    #[test]
    fn serde_uses_codes() {
        assert_eq!(serde_json::to_string(&Lang::ZhTw).unwrap(), "\"zh-TW\"");
        let l: Lang = serde_json::from_str("\"ko\"").unwrap();
        assert_eq!(l, Lang::Ko);
    }
}
