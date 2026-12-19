//! Build the active provider from settings + the DPAPI secret store.

use super::deepl::DeepLProvider;
use super::gemini::GeminiProvider;
use super::google_cloud::GoogleCloudProvider;
use super::mock::MockProvider;
use super::openai_compat::OpenAiCompatProvider;
use super::{TranslationError, TranslationProvider};
use crate::core::settings::{ProviderKind, ProviderModels};
use reqwest::Client;
use std::sync::Arc;
use zeroize::Zeroizing;

/// `key` is `None` when no key is stored for the provider.
pub fn build_provider(
    kind: ProviderKind,
    models: &ProviderModels,
    key: Option<Zeroizing<String>>,
    client: Client,
) -> Result<Arc<dyn TranslationProvider>, TranslationError> {
    if kind == ProviderKind::Mock {
        return Ok(Arc::new(MockProvider));
    }
    let key = key.filter(|k| !k.trim().is_empty()).ok_or(TranslationError::MissingApiKey)?;
    Ok(match kind {
        ProviderKind::Gemini => Arc::new(GeminiProvider::new(client, key, &models.gemini_model)?),
        ProviderKind::OpenaiCompatible => Arc::new(OpenAiCompatProvider::new(
            client,
            key,
            &models.openai_endpoint,
            &models.openai_model,
        )?),
        ProviderKind::GoogleCloud => Arc::new(GoogleCloudProvider::new(client, key)),
        ProviderKind::Deepl => Arc::new(DeepLProvider::new(client, key)),
        ProviderKind::Mock => unreachable!("handled above"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_key_is_actionable() {
        let m = ProviderModels::default();
        for kind in [ProviderKind::Gemini, ProviderKind::GoogleCloud, ProviderKind::Deepl] {
            assert_eq!(
                build_provider(kind, &m, None, Client::new()).err(),
                Some(TranslationError::MissingApiKey)
            );
        }
        assert_eq!(
            build_provider(ProviderKind::Gemini, &m, Some(Zeroizing::new("  ".into())), Client::new()).err(),
            Some(TranslationError::MissingApiKey)
        );
    }

    #[test]
    fn builds_each_provider() {
        let m = ProviderModels { openai_model: "some-model".into(), ..Default::default() };
        let key = || Some(Zeroizing::new("test-key-123456".to_string()));
        assert_eq!(build_provider(ProviderKind::Mock, &m, None, Client::new()).unwrap().id(), "mock");
        assert_eq!(build_provider(ProviderKind::Gemini, &m, key(), Client::new()).unwrap().id(), "gemini");
        assert_eq!(
            build_provider(ProviderKind::OpenaiCompatible, &m, key(), Client::new()).unwrap().id(),
            "openai_compatible"
        );
        assert_eq!(build_provider(ProviderKind::GoogleCloud, &m, key(), Client::new()).unwrap().id(), "google_cloud");
        assert_eq!(build_provider(ProviderKind::Deepl, &m, key(), Client::new()).unwrap().id(), "deepl");
    }
}
