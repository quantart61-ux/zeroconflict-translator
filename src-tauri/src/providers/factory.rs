//! Build a provider for one API connection (settings + the DPAPI secret store).

use super::deepl::DeepLProvider;
use super::gemini::GeminiProvider;
use super::google_cloud::GoogleCloudProvider;
use super::http::build_local_client;
use super::mock::MockProvider;
use super::openai_compat::OpenAiCompatProvider;
use super::{TranslationError, TranslationProvider};
use crate::core::settings::{Connection, ProviderKind};
use reqwest::Client;
use std::sync::Arc;
use zeroize::Zeroizing;

/// `key` is `None` when no key is stored for the connection. `client` is the shared
/// HTTPS-only client; a gateway on this PC gets its own plain-HTTP loopback client.
pub fn build_provider(
    conn: &Connection,
    key: Option<Zeroizing<String>>,
    client: Client,
) -> Result<Arc<dyn TranslationProvider>, TranslationError> {
    if conn.kind == ProviderKind::Mock {
        return Ok(Arc::new(MockProvider));
    }
    let key = key.filter(|k| !k.trim().is_empty());
    if !conn.needs_key() {
        // Local OpenAI-compatible gateway (OmniRoute, LiteLLM...): key optional.
        let key = key.unwrap_or_else(|| Zeroizing::new(String::new()));
        return Ok(Arc::new(OpenAiCompatProvider::new(build_local_client()?, key, &conn.endpoint, &conn.model)?));
    }
    let key = key.ok_or(TranslationError::MissingApiKey)?;
    Ok(match conn.kind {
        ProviderKind::Gemini => Arc::new(GeminiProvider::new(client, key, &conn.model)?),
        ProviderKind::OpenaiCompatible => {
            Arc::new(OpenAiCompatProvider::new(client, key, &conn.endpoint, &conn.model)?)
        }
        ProviderKind::GoogleCloud => Arc::new(GoogleCloudProvider::new(client, key)),
        ProviderKind::Deepl => Arc::new(DeepLProvider::new(client, key)),
        ProviderKind::Mock => unreachable!("handled above"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conn(kind: ProviderKind) -> Connection {
        let mut c = Connection::new(kind.id(), kind);
        c.model = match kind {
            ProviderKind::Gemini => c.model,
            _ => "some-model".into(),
        };
        c
    }

    #[test]
    fn missing_key_is_actionable() {
        for kind in [ProviderKind::Gemini, ProviderKind::GoogleCloud, ProviderKind::Deepl, ProviderKind::OpenaiCompatible] {
            assert_eq!(build_provider(&conn(kind), None, Client::new()).err(), Some(TranslationError::MissingApiKey));
        }
        assert_eq!(
            build_provider(&conn(ProviderKind::Gemini), Some(Zeroizing::new("  ".into())), Client::new()).err(),
            Some(TranslationError::MissingApiKey)
        );
    }

    #[test]
    fn builds_each_provider() {
        let key = || Some(Zeroizing::new("test-key-123456".to_string()));
        assert_eq!(build_provider(&conn(ProviderKind::Mock), None, Client::new()).unwrap().id(), "mock");
        for kind in [ProviderKind::Gemini, ProviderKind::OpenaiCompatible, ProviderKind::GoogleCloud, ProviderKind::Deepl] {
            assert_eq!(build_provider(&conn(kind), key(), Client::new()).unwrap().id(), kind.id());
        }
    }

    #[test]
    fn local_gateway_works_without_key() {
        let mut c = conn(ProviderKind::OpenaiCompatible);
        c.endpoint = "http://localhost:20128/v1".into();
        assert_eq!(build_provider(&c, None, Client::new()).unwrap().id(), "openai_compatible");
    }
}
