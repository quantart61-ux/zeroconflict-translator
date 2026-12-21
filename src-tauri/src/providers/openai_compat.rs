//! Generic OpenAI-compatible `/chat/completions` adapter (BYOK, HTTPS enforced).

use super::http::{map_reqwest_error, read_json, validate_endpoint};
use super::prompt::{system_prompt, wrap_source};
use super::{BoxFuture, TranslationError, TranslationProvider, TranslationRequest, TranslationResponse};
use reqwest::{Client, Url};
use serde_json::{Value, json};
use zeroize::Zeroizing;

pub struct OpenAiCompatProvider {
    client: Client,
    api_key: Zeroizing<String>,
    url: Url,
    model: String,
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
        Ok(Self { client, api_key, url, model: model.to_string() })
    }

    pub fn url(&self) -> &Url {
        &self.url
    }
}

pub fn build_body(model: &str, req: &TranslationRequest) -> Value {
    json!({
        "model": model,
        "n": 1,
        "messages": [
            { "role": "system", "content": system_prompt(req.target_lang, req.source_lang, req.game_tone, &req.game, &req.glossary) },
            { "role": "user", "content": wrap_source(&req.text) }
        ]
    })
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
            let mut post = self.client.post(self.url.clone());
            // A gateway on this PC may run without a key.
            if !self.api_key.is_empty() {
                post = post.bearer_auth(self.api_key.as_str());
            }
            let resp = post
                .json(&build_body(&self.model, req))
                .send()
                .await
                .map_err(|e| map_reqwest_error(&e))?;
            let v = read_json(resp).await?;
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
