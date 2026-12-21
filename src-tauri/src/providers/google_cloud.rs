//! Google Cloud Translation v2 (Basic) adapter. Key sent via `x-goog-api-key` header.

use super::http::{map_reqwest_error, read_json};
use super::{BoxFuture, TranslationError, TranslationProvider, TranslationRequest, TranslationResponse};
use crate::core::lang::Lang;
use reqwest::Client;
use serde_json::{Value, json};
use zeroize::Zeroizing;

const URL: &str = "https://translation.googleapis.com/language/translate/v2";

pub struct GoogleCloudProvider {
    client: Client,
    api_key: Zeroizing<String>,
}

impl GoogleCloudProvider {
    pub fn new(client: Client, api_key: Zeroizing<String>) -> Self {
        Self { client, api_key }
    }
}

pub fn build_body(req: &TranslationRequest) -> Value {
    let mut body = json!({
        "q": [req.text.as_str()],
        "target": req.target_lang.code(),
        // Plain text: the API must not return HTML entities.
        "format": "text"
    });
    if let Some(src) = req.source_lang {
        body["source"] = json!(src.code());
    }
    body
}

pub fn parse_response(v: &Value) -> Result<(String, Option<Lang>), TranslationError> {
    let t = v
        .pointer("/data/translations/0")
        .ok_or_else(|| TranslationError::ProviderError("no_translations".into()))?;
    let text = t
        .get("translatedText")
        .and_then(Value::as_str)
        .ok_or_else(|| TranslationError::ProviderError("bad_response".into()))?;
    let detected = t
        .get("detectedSourceLanguage")
        .and_then(Value::as_str)
        .and_then(Lang::from_code);
    Ok((text.to_string(), detected))
}

impl TranslationProvider for GoogleCloudProvider {
    fn id(&self) -> &'static str {
        "google_cloud"
    }

    fn translate<'a>(
        &'a self,
        req: &'a TranslationRequest,
    ) -> BoxFuture<'a, Result<TranslationResponse, TranslationError>> {
        Box::pin(async move {
            let resp = self
                .client
                .post(URL)
                .header("x-goog-api-key", self.api_key.as_str())
                .json(&build_body(req))
                .send()
                .await
                .map_err(|e| map_reqwest_error(&e))?;
            let v = read_json(resp).await?;
            let (translated_text, detected_source) = parse_response(&v)?;
            Ok(TranslationResponse { translated_text, detected_source, provider_id: "google_cloud".into() })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_and_parse() {
        let req = TranslationRequest {
            text: "你好".into(),
            source_lang: Some(Lang::ZhCn),
            target_lang: Lang::Vi,
            game_tone: false,
            game: String::new(),
            glossary: Vec::new(),
            timeout_ms: 5000,
        };
        let b = build_body(&req);
        assert_eq!(b["target"], "vi");
        assert_eq!(b["source"], "zh-CN");
        assert_eq!(b["format"], "text");
        let v = json!({"data":{"translations":[{"translatedText":"Xin chào","detectedSourceLanguage":"zh-CN"}]}});
        assert_eq!(parse_response(&v).unwrap(), ("Xin chào".to_string(), Some(Lang::ZhCn)));
        assert!(parse_response(&json!({"data":{}})).is_err());
    }
}
