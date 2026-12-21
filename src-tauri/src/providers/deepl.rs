//! DeepL API v2 adapter. Free keys (`:fx`) use `api-free.deepl.com`.

use super::http::{map_reqwest_error, read_json};
use super::{BoxFuture, TranslationError, TranslationProvider, TranslationRequest, TranslationResponse};
use crate::core::lang::Lang;
use reqwest::Client;
use serde_json::{Value, json};
use zeroize::Zeroizing;

pub struct DeepLProvider {
    client: Client,
    api_key: Zeroizing<String>,
}

impl DeepLProvider {
    pub fn new(client: Client, api_key: Zeroizing<String>) -> Self {
        Self { client, api_key }
    }
}

pub fn endpoint_for_key(key: &str) -> &'static str {
    if key.trim().ends_with(":fx") {
        "https://api-free.deepl.com/v2/translate"
    } else {
        "https://api.deepl.com/v2/translate"
    }
}

pub fn target_code(l: Lang) -> &'static str {
    match l {
        Lang::Vi => "VI",
        Lang::En => "EN-US",
        Lang::ZhCn => "ZH-HANS",
        Lang::ZhTw => "ZH-HANT",
        Lang::Ko => "KO",
        Lang::Ja => "JA",
        Lang::Th => "TH",
        Lang::Id => "ID",
        Lang::Ru => "RU",
        Lang::Es => "ES",
        Lang::Pt => "PT-BR",
        Lang::Fr => "FR",
        Lang::De => "DE",
        Lang::Tr => "TR",
        Lang::It => "IT",
    }
}

pub fn source_code(l: Lang) -> &'static str {
    match l {
        Lang::Vi => "VI",
        Lang::En => "EN",
        Lang::ZhCn | Lang::ZhTw => "ZH",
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

fn lang_from_deepl(code: &str) -> Option<Lang> {
    match code.to_ascii_uppercase().as_str() {
        "VI" => Some(Lang::Vi),
        c if c.starts_with("EN") => Some(Lang::En),
        "ZH" | "ZH-HANS" => Some(Lang::ZhCn),
        "ZH-HANT" => Some(Lang::ZhTw),
        // One code per language, regional variants included ("PT-BR").
        c => Lang::from_code(c),
    }
}

pub fn build_body(req: &TranslationRequest) -> Value {
    let mut body = json!({ "text": [req.text.as_str()], "target_lang": target_code(req.target_lang) });
    if let Some(src) = req.source_lang {
        body["source_lang"] = json!(source_code(src));
    }
    // DeepL's `context` steers the translation and is not itself translated.
    let game = crate::core::settings::clean_game_name(&req.game);
    if !game.is_empty() {
        body["context"] = json!(format!("Chat between players of the video game {game}."));
    }
    body
}

pub fn parse_response(v: &Value) -> Result<(String, Option<Lang>), TranslationError> {
    let t = v
        .pointer("/translations/0")
        .ok_or_else(|| TranslationError::ProviderError("no_translations".into()))?;
    let text = t
        .get("text")
        .and_then(Value::as_str)
        .ok_or_else(|| TranslationError::ProviderError("bad_response".into()))?;
    let detected = t.get("detected_source_language").and_then(Value::as_str).and_then(lang_from_deepl);
    Ok((text.to_string(), detected))
}

impl TranslationProvider for DeepLProvider {
    fn id(&self) -> &'static str {
        "deepl"
    }

    fn translate<'a>(
        &'a self,
        req: &'a TranslationRequest,
    ) -> BoxFuture<'a, Result<TranslationResponse, TranslationError>> {
        Box::pin(async move {
            // Header value is built in a buffer that is wiped after the request is built.
            let auth = Zeroizing::new(format!("DeepL-Auth-Key {}", self.api_key.as_str()));
            let resp = self
                .client
                .post(endpoint_for_key(&self.api_key))
                .header("Authorization", auth.as_str())
                .json(&build_body(req))
                .send()
                .await
                .map_err(|e| map_reqwest_error(&e))?;
            let v = read_json(resp).await?;
            let (translated_text, detected_source) = parse_response(&v)?;
            Ok(TranslationResponse { translated_text, detected_source, provider_id: "deepl".into() })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_selection() {
        assert_eq!(endpoint_for_key("abc:fx"), "https://api-free.deepl.com/v2/translate");
        assert_eq!(endpoint_for_key("abc"), "https://api.deepl.com/v2/translate");
    }

    #[test]
    fn body_and_parse() {
        let req = TranslationRequest {
            text: "안녕".into(),
            source_lang: Some(Lang::Ko),
            target_lang: Lang::ZhTw,
            game_tone: false,
            game: String::new(),
            glossary: Vec::new(),
            timeout_ms: 5000,
        };
        let b = build_body(&req);
        assert_eq!(b["target_lang"], "ZH-HANT");
        assert_eq!(b["source_lang"], "KO");
        assert!(b.get("context").is_none());
        let mut req = req.clone();
        req.game = "Dota 2".into();
        assert_eq!(build_body(&req)["context"], "Chat between players of the video game Dota 2.");
        let v = json!({"translations":[{"detected_source_language":"KO","text":"你好"}]});
        assert_eq!(parse_response(&v).unwrap(), ("你好".to_string(), Some(Lang::Ko)));
    }

    /// Codes from DeepL's own API description (openapi.yaml, read 2026-12-22).
    #[test]
    fn codes_of_the_added_languages() {
        assert_eq!((target_code(Lang::Pt), source_code(Lang::Pt)), ("PT-BR", "PT"));
        assert_eq!((target_code(Lang::Th), target_code(Lang::Id), target_code(Lang::Ja)), ("TH", "ID", "JA"));
        for l in Lang::ALL.into_iter().filter(|l| !l.is_chinese()) {
            assert_eq!(lang_from_deepl(source_code(l)), Some(l));
        }
        assert_eq!(lang_from_deepl("PL"), None);
    }
}
