//! Generic OpenAI-compatible `/chat/completions` adapter (BYOK, HTTPS enforced).

use super::http::{map_reqwest_error, read_json, validate_endpoint};
use super::prompt::{system_prompt, wrap_source};
use super::{BoxFuture, TranslationError, TranslationProvider, TranslationRequest, TranslationResponse};
use reqwest::{Client, Url};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};
use zeroize::Zeroizing;

pub struct OpenAiCompatProvider {
    client: Client,
    api_key: Zeroizing<String>,
    url: Url,
    model: String,
    /// Send the speed hint (`reasoning_effort`) until the server rejects it
    /// once; kept in RAM for this connection (see `speed_hint_rejected`).
    hints: AtomicBool,
}

impl OpenAiCompatProvider {
    pub fn new(
        client: Client,
        api_key: Zeroizing<String>,
        endpoint: &str,
        model: &str,
    ) -> Result<Self, TranslationError> {
        let base = validate_endpoint(endpoint)?;
        let joined = format!("{}/chat/completions", base.as_str().trim_end_matches('/'));
        let url = Url::parse(&joined).map_err(|_| TranslationError::InvalidConfig("endpoint_invalid".into()))?;
        let model = model.trim();
        if model.is_empty() {
            return Err(TranslationError::InvalidConfig("model_missing".into()));
        }
        Ok(Self { client, api_key, url, model: model.to_string(), hints: AtomicBool::new(true) })
    }

    pub fn url(&self) -> &Url {
        &self.url
    }

    async fn post(&self, req: &TranslationRequest, hints: bool) -> Result<Value, TranslationError> {
        let mut post = self.client.post(self.url.clone());
        // A gateway on this PC may run without a key.
        if !self.api_key.is_empty() {
            post = post.bearer_auth(self.api_key.as_str());
        }
        let resp = post
            .json(&build_body(&self.model, req, hints))
            .send()
            .await
            .map_err(|e| map_reqwest_error(&e))?;
        read_json(resp).await
    }
}

/// `hints`: ask a reasoning model to think little (`reasoning_effort: low`).
/// A chat line needs no long reasoning, and thinking is most of the wait on
/// reasoning models (measured 2026-12-23: 2.8 s for a short line through a
/// gateway). Servers that do not know the field may reject it: see
/// `speed_hint_rejected`.
pub fn build_body(model: &str, req: &TranslationRequest, hints: bool) -> Value {
    let mut body = json!({
        "model": model,
        "n": 1,
        "messages": [
            { "role": "system", "content": system_prompt(req.target_lang, req.source_lang, req.game_tone, &req.game, &req.glossary) },
            { "role": "user", "content": wrap_source(&req.text) }
        ]
    });
    if hints {
        body["reasoning_effort"] = json!("low");
    }
    body
}

/// A 400/422 answer to a request that carried a speed hint: the server may not
/// know the field. The request is sent once more without it, and the hint is
/// not sent again on this connection until the app restarts.
pub fn speed_hint_rejected(e: &TranslationError) -> bool {
    matches!(e, TranslationError::ProviderError(code) if code == "http_400" || code == "http_422")
}

/// `choices[0].message.content` as a string or an array of parts. Only `text`
/// parts (or untyped parts) are kept: reasoning/other part types never leak in.
pub fn parse_response(v: &Value) -> Result<String, TranslationError> {
    let content = v
        .pointer("/choices/0/message/content")
        .ok_or_else(|| TranslationError::ProviderError("no_choices".into()))?;
    let text = match content {
        Value::String(s) => s.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter(|p| p.get("type").and_then(Value::as_str).is_none_or(|t| t == "text"))
            .filter_map(|p| p.get("text").and_then(Value::as_str))
            .collect(),
        _ => String::new(),
    };
    if text.trim().is_empty() {
        return Err(TranslationError::ProviderError("empty_output".into()));
    }
    Ok(text)
}

impl TranslationProvider for OpenAiCompatProvider {
    fn id(&self) -> &'static str {
        "openai_compatible"
    }

    fn is_llm(&self) -> bool {
        true
    }

    fn translate<'a>(
        &'a self,
        req: &'a TranslationRequest,
    ) -> BoxFuture<'a, Result<TranslationResponse, TranslationError>> {
        Box::pin(async move {
            let hints = self.hints.load(Ordering::Relaxed);
            let v = match self.post(req, hints).await {
                Err(e) if hints && speed_hint_rejected(&e) => {
                    self.hints.store(false, Ordering::Relaxed);
                    self.post(req, false).await?
                }
                other => other?,
            };
            Ok(TranslationResponse {
                translated_text: parse_response(&v)?,
                detected_source: None,
                provider_id: "openai_compatible".into(),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_url_and_validates() {
        let c = Client::new();
        let k = || Zeroizing::new("k".repeat(20));
        let p = OpenAiCompatProvider::new(c.clone(), k(), "https://api.openai.com/v1/", "m").unwrap();
        assert_eq!(p.url().as_str(), "https://api.openai.com/v1/chat/completions");
        assert!(OpenAiCompatProvider::new(c.clone(), k(), "http://x.com/v1", "m").is_err());
        let local = OpenAiCompatProvider::new(c.clone(), Zeroizing::new(String::new()), "http://localhost:20128/v1", "auto")
            .unwrap();
        assert_eq!(local.url().as_str(), "http://localhost:20128/v1/chat/completions");
        assert_eq!(
            OpenAiCompatProvider::new(c, k(), "https://x.com/v1", " ").err(),
            Some(TranslationError::InvalidConfig("model_missing".into()))
        );
    }

    #[test]
    fn speed_hint_is_sent_until_rejected() {
        let req = TranslationRequest {
            text: "di mid".into(),
            source_lang: None,
            target_lang: crate::core::lang::Lang::En,
            game_tone: true,
            game: String::new(),
            glossary: Vec::new(),
            timeout_ms: 5000,
        };
        assert_eq!(build_body("m", &req, true)["reasoning_effort"], "low");
        assert!(build_body("m", &req, false).get("reasoning_effort").is_none());
        assert!(speed_hint_rejected(&TranslationError::ProviderError("http_400".into())));
        assert!(speed_hint_rejected(&TranslationError::ProviderError("http_422".into())));
        assert!(!speed_hint_rejected(&TranslationError::ProviderError("http_500".into())));
        assert!(!speed_hint_rejected(&TranslationError::InvalidApiKey));
    }

    #[test]
    fn parses_string_and_parts() {
        let v = json!({"choices":[{"message":{"content":"  去中路 "}}]});
        assert_eq!(parse_response(&v).unwrap(), "  去中路 ");
        let v = json!({"choices":[{"message":{"content":[{"type":"text","text":"안녕"}]}}]});
        assert_eq!(parse_response(&v).unwrap(), "안녕");
        let v = json!({"choices":[{"message":{"content":[
            {"type":"reasoning","text":"let me think"},
            {"type":"text","text":"Xin chào"}
        ]}}]});
        assert_eq!(parse_response(&v).unwrap(), "Xin chào");
        assert!(parse_response(&json!({"choices":[]})).is_err());
        assert!(parse_response(&json!({"choices":[{"message":{"content":""}}]})).is_err());
    }
}
