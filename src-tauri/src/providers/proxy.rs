//! Backend Proxy provider — placeholder interface for v2.
//!
//! A future hosted proxy would own quota, rate limiting and a shared cache so
//! users need no key. v1 ships NO server URL and NO secret; this type only fixes
//! the contract so it can be wired in without touching `core/`.

use super::{BoxFuture, TranslationError, TranslationProvider, TranslationRequest, TranslationResponse};

/// Configuration a v2 proxy would need. Never populated in v1.
#[derive(Debug, Clone, Default)]
pub struct BackendProxyConfig {
    /// HTTPS base URL of the proxy (must be validated with `validate_https_endpoint`).
    pub base_url: Option<String>,
    /// Anonymous per-install id for quota accounting (no personal data).
    pub install_id: Option<String>,
}

pub struct BackendProxyProvider {
    #[allow(dead_code)]
    config: BackendProxyConfig,
}

impl BackendProxyProvider {
    pub fn new(config: BackendProxyConfig) -> Self {
        Self { config }
    }
}

impl TranslationProvider for BackendProxyProvider {
    fn id(&self) -> &'static str {
        "proxy"
    }

    fn translate<'a>(
        &'a self,
        _req: &'a TranslationRequest,
    ) -> BoxFuture<'a, Result<TranslationResponse, TranslationError>> {
        Box::pin(async { Err(TranslationError::ProviderError("proxy_not_available".into())) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::lang::Lang;

    #[tokio::test]
    async fn proxy_is_inert_in_v1() {
        let p = BackendProxyProvider::new(BackendProxyConfig::default());
        let req = TranslationRequest {
            text: "hi there".into(),
            source_lang: None,
            target_lang: Lang::Vi,
            game_tone: true,
            game: String::new(),
            glossary: Vec::new(),
            timeout_ms: 5000,
        };
        assert_eq!(
            p.translate(&req).await.unwrap_err(),
            TranslationError::ProviderError("proxy_not_available".into())
        );
    }
}
