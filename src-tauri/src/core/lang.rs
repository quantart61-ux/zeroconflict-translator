//! Languages the app translates between.

use serde::{Deserialize, Serialize};

/// Supported languages: the five of Phase 1, and ten more added 2026-12-22.
/// The interface itself exists in the first five only (`settings::UiLang`).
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
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "th")]
    Th,
    #[serde(rename = "id")]
    Id,
    #[serde(rename = "ru")]
    Ru,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "pt")]
    Pt,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "tr")]
    Tr,
    #[serde(rename = "it")]
    It,
}

impl Lang {
    /// Canonical order used for Tab cycling and menus.
    pub const ALL: [Lang; 15] = [
        Lang::ZhCn, Lang::ZhTw, Lang::Ko, Lang::En, Lang::Vi,
        Lang::Ja, Lang::Th, Lang::Id, Lang::Ru, Lang::Es,
        Lang::Pt, Lang::Fr, Lang::De, Lang::Tr, Lang::It,
    ];

    /// Languages switched on at first run. The others are one click away in
    /// Settings: with all of them on, Tab in the quick bar would take 14 presses.
    pub const DEFAULT_ENABLED: [Lang; 5] = [Lang::ZhCn, Lang::ZhTw, Lang::Ko, Lang::En, Lang::Vi];

    /// BCP-47-ish code used in settings and IPC.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Vi => "vi",
            Lang::En => "en",
            Lang::ZhCn => "zh-CN",
            Lang::ZhTw => "zh-TW",
            Lang::Ko => "ko",
            Lang::Ja => "ja",
            Lang::Th => "th",
            Lang::Id => "id",
            Lang::Ru => "ru",
            Lang::Es => "es",
            Lang::Pt => "pt",
            Lang::Fr => "fr",
            Lang::De => "de",
            Lang::Tr => "tr",
            Lang::It => "it",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        match code.trim() {
            c if c.eq_ignore_ascii_case("vi") => Some(Lang::Vi),
            c if c.eq_ignore_ascii_case("en") => Some(Lang::En),
            c if c.eq_ignore_ascii_case("zh-CN") || c.eq_ignore_ascii_case("zh") => Some(Lang::ZhCn),
            c if c.eq_ignore_ascii_case("zh-TW") => Some(Lang::ZhTw),
            // Regional codes some services return ("pt-BR", "es-419", "fr-CA").
            c => {
                let base = c.split(['-', '_']).next().unwrap_or(c);
                Lang::ALL.into_iter().filter(|l| !l.is_chinese()).find(|l| l.code().eq_ignore_ascii_case(base))
            }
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
            Lang::Ja => "JA",
            Lang::Th => "TH",
            Lang::Id => "ID",
            Lang::Ru => "RU",
            Lang::Es => "ES",
            Lang::Pt => "PT",
            Lang::Fr => "FR",
            Lang::De => "DE",
            Lang::Tr => "TR",
            Lang::It => "IT",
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
            Lang::Ja => "Japanese",
            Lang::Th => "Thai",
            Lang::Id => "Indonesian",
            Lang::Ru => "Russian",
            Lang::Es => "Spanish",
            Lang::Pt => "Brazilian Portuguese",
            Lang::Fr => "French",
            Lang::De => "German",
            Lang::Tr => "Turkish",
            Lang::It => "Italian",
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
            Lang::ZhCn | Lang::ZhTw | Lang::Ko | Lang::Ja => LangInput::WindowsIme,
            Lang::En | Lang::Th | Lang::Id | Lang::Ru | Lang::Es | Lang::Pt | Lang::Fr | Lang::De | Lang::Tr | Lang::It => {
                LangInput::PlainKeys
            }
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
    /// The keyboard layout gives the letters, nothing to convert (English,
    /// Russian, Thai, accents typed on a national layout).
    PlainKeys,
    /// A Windows input method with a candidate window (Pinyin, Bopomofo,
    /// Cangjie, Hangul, Japanese kana to kanji). The app never sees the keys turn into characters.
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
        assert_eq!(Lang::from_code("fr-CA"), Some(Lang::Fr));
        assert_eq!(Lang::from_code("pt-BR"), Some(Lang::Pt));
        assert_eq!(Lang::from_code("ar"), None);
        assert_eq!(Lang::from_code(""), None);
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

    #[test]
    fn every_language_round_trips() {
        for l in Lang::ALL {
            assert_eq!(Lang::from_code(l.code()), Some(l));
            assert_eq!(serde_json::to_string(&l).unwrap(), format!("\"{}\"", l.code()));
            assert_eq!(l.badge(), l.code().to_uppercase());
        }
    }
}
