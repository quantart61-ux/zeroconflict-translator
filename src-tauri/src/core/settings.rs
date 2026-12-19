//! Non-sensitive user preferences (persisted as `settings.json`). No secrets here.

use super::filters::MAX_TEXT_CHARS;
use super::hotkey::Hotkey;
use super::lang::Lang;
use super::placement::ToastCorner;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum UiLang {
    #[default]
    Vi,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TriggerMode {
    #[default]
    DoubleCopy,
    SingleCopy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    #[default]
    Gemini,
    OpenaiCompatible,
    GoogleCloud,
    Deepl,
    Mock,
}

impl ProviderKind {
    pub const ALL: [ProviderKind; 5] = [
        ProviderKind::Gemini,
        ProviderKind::OpenaiCompatible,
        ProviderKind::GoogleCloud,
        ProviderKind::Deepl,
        ProviderKind::Mock,
    ];

    pub fn id(self) -> &'static str {
        match self {
            ProviderKind::Gemini => "gemini",
            ProviderKind::OpenaiCompatible => "openai_compatible",
            ProviderKind::GoogleCloud => "google_cloud",
            ProviderKind::Deepl => "deepl",
            ProviderKind::Mock => "mock",
        }
    }

    pub fn from_id(id: &str) -> Option<ProviderKind> {
        Self::ALL.into_iter().find(|p| p.id() == id)
    }

    pub fn needs_key(self) -> bool {
        !matches!(self, ProviderKind::Mock)
    }
}

/// Flash-Lite: measured 0.35–0.7 s per chat line (Flash: 4–17 s, over the 5 s cap).
pub const DEFAULT_GEMINI_MODEL: &str = "gemini-flash-lite-latest";
pub const DEFAULT_OPENAI_ENDPOINT: &str = "https://api.openai.com/v1";

/// Non-secret model names and HTTPS endpoint overrides.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProviderModels {
    pub gemini_model: String,
    pub openai_endpoint: String,
    pub openai_model: String,
}

impl Default for ProviderModels {
    fn default() -> Self {
        Self {
            gemini_model: DEFAULT_GEMINI_MODEL.into(),
            openai_endpoint: DEFAULT_OPENAI_ENDPOINT.into(),
            openai_model: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub ui_lang: UiLang,
    pub native_lang: Lang,
    pub target_lang: Lang,
    pub enabled_target_langs: Vec<Lang>,
    pub trigger_mode: TriggerMode,
    pub double_copy_window_ms: u64,
    pub hotkey_quick_input: String,
    /// Empty string = unassigned.
    pub hotkey_toggle_pause: String,
    pub toast_corner: ToastCorner,
    pub toast_opacity: f64,
    pub toast_font_size: u32,
    pub toast_margin_pct: f64,
    pub toast_max_chars: usize,
    pub strip_chat_prefix: bool,
    pub auto_paste_enabled: bool,
    pub active_provider: ProviderKind,
    pub provider_models: ProviderModels,
    pub disclaimer_accepted: bool,
    pub launch_at_startup: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ui_lang: UiLang::Vi,
            native_lang: Lang::Vi,
            target_lang: Lang::ZhCn,
            enabled_target_langs: Lang::ALL.to_vec(),
            trigger_mode: TriggerMode::DoubleCopy,
            double_copy_window_ms: 500,
            hotkey_quick_input: "Ctrl+Alt+T".into(),
            hotkey_toggle_pause: "Ctrl+Alt+P".into(),
            toast_corner: ToastCorner::TopRight,
            toast_opacity: 0.88,
            toast_font_size: 15,
            toast_margin_pct: 3.0,
            toast_max_chars: MAX_TEXT_CHARS,
            strip_chat_prefix: true,
            auto_paste_enabled: false,
            active_provider: ProviderKind::Gemini,
            provider_models: ProviderModels::default(),
            disclaimer_accepted: false,
            launch_at_startup: false,
        }
    }
}

/// Model names sent in a JSON body may contain `/` and `:` (e.g. `org/model`, `ft:...`).
fn clean_model_name(s: &str) -> String {
    s.trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':' | '/'))
        .take(96)
        .collect()
}

/// Gemini model names are placed in the URL path: strict charset, no leading dots.
pub fn clean_url_model_name(s: &str) -> String {
    let filtered: String = s
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .take(96)
        .collect();
    filtered.trim_start_matches('.').to_string()
}

impl Settings {
    /// Clamp every value into its allowed range. Idempotent.
    pub fn normalized(mut self) -> Settings {
        let d = Settings::default();
        self.double_copy_window_ms = self.double_copy_window_ms.clamp(250, 1000);
        self.toast_opacity = if self.toast_opacity.is_finite() {
            self.toast_opacity.clamp(0.5, 1.0)
        } else {
            d.toast_opacity
        };
        self.toast_font_size = self.toast_font_size.clamp(14, 16);
        self.toast_margin_pct = if self.toast_margin_pct.is_finite() {
            self.toast_margin_pct.clamp(0.0, 10.0)
        } else {
            d.toast_margin_pct
        };
        self.toast_max_chars = self.toast_max_chars.clamp(50, MAX_TEXT_CHARS);

        self.enabled_target_langs.dedup();
        let mut enabled: Vec<Lang> =
            Lang::ALL.into_iter().filter(|l| self.enabled_target_langs.contains(l)).collect();
        if !enabled.iter().any(|l| *l != self.native_lang) {
            enabled = Lang::ALL.to_vec();
        }
        self.enabled_target_langs = enabled;
        if self.target_lang == self.native_lang || !self.enabled_target_langs.contains(&self.target_lang) {
            self.target_lang = crate::core::router::target_cycle(&self.enabled_target_langs, self.native_lang)[0];
        }

        self.hotkey_quick_input = Hotkey::parse(&self.hotkey_quick_input)
            .map(|h| h.to_display())
            .unwrap_or(d.hotkey_quick_input);
        self.hotkey_toggle_pause = if self.hotkey_toggle_pause.trim().is_empty() {
            String::new()
        } else {
            Hotkey::parse(&self.hotkey_toggle_pause).map(|h| h.to_display()).unwrap_or_default()
        };
        if self.hotkey_toggle_pause == self.hotkey_quick_input {
            self.hotkey_toggle_pause.clear();
        }

        let m = &mut self.provider_models;
        m.gemini_model = clean_url_model_name(&m.gemini_model);
        if m.gemini_model.is_empty() {
            m.gemini_model = DEFAULT_GEMINI_MODEL.into();
        }
        m.openai_model = clean_model_name(&m.openai_model);
        m.openai_endpoint = m.openai_endpoint.trim().chars().take(256).collect();
        // settings.json holds no secrets: an endpoint that could carry credentials
        // (user:pass@host, ?api_key=..., #...) is never kept, even if hand-edited.
        let may_carry_secret = m.openai_endpoint.chars().any(|c| matches!(c, '@' | '?' | '#') || c.is_whitespace());
        if m.openai_endpoint.is_empty() || may_carry_secret {
            m.openai_endpoint = DEFAULT_OPENAI_ENDPOINT.into();
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_spec() {
        let s = Settings::default();
        assert_eq!(s.native_lang, Lang::Vi);
        assert_eq!(s.target_lang, Lang::ZhCn);
        assert_eq!(s.double_copy_window_ms, 500);
        assert!(!s.auto_paste_enabled);
        assert!(s.strip_chat_prefix);
        assert!(!s.disclaimer_accepted);
        assert_eq!(s.toast_max_chars, 500);
        let json = serde_json::to_value(&s).unwrap();
        assert_eq!(json["trigger_mode"], "double_copy");
        assert_eq!(json["toast_corner"], "top-right");
        assert_eq!(json["active_provider"], "gemini");
        assert_eq!(json["target_lang"], "zh-CN");
    }

    #[test]
    fn partial_json_uses_defaults() {
        let s: Settings = serde_json::from_str(r#"{"native_lang":"en"}"#).unwrap();
        assert_eq!(s.native_lang, Lang::En);
        assert_eq!(s.hotkey_quick_input, "Ctrl+Alt+T");
    }

    #[test]
    fn normalization_clamps() {
        let s = Settings {
            toast_opacity: 7.0,
            toast_font_size: 40,
            toast_max_chars: 9999,
            double_copy_window_ms: 1,
            target_lang: Lang::Vi, // same as native => fixed
            hotkey_quick_input: "T".into(),
            provider_models: ProviderModels {
                gemini_model: "../../evil?x=1".into(),
                ..Default::default()
            },
            ..Default::default()
        }
        .normalized();
        assert_eq!(s.toast_opacity, 1.0);
        assert_eq!(s.toast_font_size, 16);
        assert_eq!(s.toast_max_chars, 500);
        assert_eq!(s.double_copy_window_ms, 250);
        assert_ne!(s.target_lang, Lang::Vi);
        assert_eq!(s.hotkey_quick_input, "Ctrl+Alt+T");
        assert_eq!(s.provider_models.gemini_model, "evilx1");
        assert_eq!(s.clone().normalized(), s);
    }

    #[test]
    fn endpoint_that_could_carry_credentials_is_dropped() {
        for bad in [
            "https://api.example.com/v1?api_key=SECRET",
            "https://user:SECRET@api.example.com/v1",
            "https://api.example.com/v1#SECRET",
            "https://api.example.com/v1 SECRET",
            // Review round 2: the whole URL must be replaced, never stripped char by char.
            "https://user:SECRET@evil.example/v1?key=SECRET",
        ] {
            let mut s = Settings::default();
            s.provider_models.openai_endpoint = bad.into();
            let s = s.normalized();
            assert_eq!(s.provider_models.openai_endpoint, DEFAULT_OPENAI_ENDPOINT, "{bad}");
            let json = serde_json::to_string(&s).unwrap();
            assert!(!json.contains("SECRET") && !json.contains("evil"), "{bad}");
        }
        let mut s = Settings::default();
        s.provider_models.openai_endpoint = "https://openrouter.ai/api/v1".into();
        assert_eq!(s.normalized().provider_models.openai_endpoint, "https://openrouter.ai/api/v1");
    }
}
