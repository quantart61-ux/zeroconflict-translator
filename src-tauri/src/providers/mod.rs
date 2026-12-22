//! Translation provider contracts + adapters.

pub mod deepl;
pub mod factory;
pub mod gemini;
pub mod google_cloud;
pub mod http;
pub mod mock;
pub mod openai_compat;
pub mod parse;
pub mod prompt;
pub mod proxy;

#[cfg(test)]
mod contract_tests;

use crate::core::filters::MAX_TEXT_CHARS;
use crate::core::lang::Lang;
use crate::security::sanitizer::sanitize_text;
use serde::Serialize;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;
use zeroize::Zeroize;

pub const DEFAULT_TIMEOUT_MS: u64 = 5000;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

#[derive(Debug, Clone)]
pub struct TranslationRequest {
    pub text: String,
    pub source_lang: Option<Lang>,
    pub target_lang: Lang,
    /// Ask LLM providers to keep gaming terms / shorthand natural.
    pub game_tone: bool,
    /// Game being played (user setting, cleaned), or empty.
    pub game: String,
    /// Terms of that game found in the text: (Vietnamese, English). LLM
    /// providers get them as terminology data; others ignore them.
    pub glossary: Vec<(String, String)>,
    pub timeout_ms: u64,
}

impl Drop for TranslationRequest {
    fn drop(&mut self) {
        self.text.zeroize();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranslationResponse {
    pub translated_text: String,
    pub detected_source: Option<Lang>,
    pub provider_id: String,
}

/// Typed, secret-free failures. `ProviderError.code` is always one of our own
/// short codes, never raw server text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "code", rename_all = "snake_case")]
pub enum TranslationError {
    MissingApiKey,
    InvalidApiKey,
    /// Short-term limit (per minute). Carries the provider's suggested wait in
    /// whole seconds when it sent one.
    RateLimited(Option<String>),
    /// Long-term quota used up (Gemini daily free tier, DeepL monthly characters).
    QuotaExhausted,
    Timeout,
    NetworkError,
    TextTooLong,
    InvalidConfig(String),
    ProviderError(String),
    /// The DPAPI key store exists but could not be read/decrypted.
    SecretStore,
}

impl TranslationError {
    /// Stable code used by the UI for localized messages and by error logs.
    pub fn code(&self) -> &'static str {
        match self {
            TranslationError::MissingApiKey => "missing_api_key",
            TranslationError::InvalidApiKey => "invalid_api_key",
            TranslationError::RateLimited(_) => "rate_limited",
            TranslationError::QuotaExhausted => "quota_exhausted",
            TranslationError::Timeout => "timeout",
            TranslationError::NetworkError => "network_error",
            TranslationError::TextTooLong => "text_too_long",
            TranslationError::InvalidConfig(_) => "invalid_config",
            TranslationError::ProviderError(_) => "provider_error",
            TranslationError::SecretStore => "secret_store",
        }
    }

    /// Optional detail code (e.g. `http_500`), safe to display.
    pub fn detail(&self) -> Option<&str> {
        match self {
            TranslationError::InvalidConfig(c) | TranslationError::ProviderError(c) => Some(c),
            TranslationError::RateLimited(secs) => secs.as_deref(),
            _ => None,
        }
    }

    /// Another API connection may succeed where this one failed. Only an input
    /// the app itself refuses (too long) would fail everywhere.
    pub fn allows_failover(&self) -> bool {
        !matches!(self, TranslationError::TextTooLong)
    }

    /// Worth one quick retry: a dropped connection or an overloaded server.
    pub fn is_transient(&self) -> bool {
        match self {
            TranslationError::NetworkError => true,
            TranslationError::ProviderError(c) => matches!(c.as_str(), "http_500" | "http_502" | "http_503"),
            _ => false,
        }
    }
}

/// Pause before the single retry of a transient failure.
const RETRY_PAUSE: Duration = Duration::from_millis(250);
/// Only retry if at least this much of the time budget is left.
const MIN_RETRY_BUDGET: Duration = Duration::from_millis(1500);

pub trait TranslationProvider: Send + Sync {
    fn id(&self) -> &'static str;
    /// LLM output may carry chat noise (quotes, "Translation:", fences) that is
    /// cleaned off. Classic MT output is real text and is only sanitized.
    fn is_llm(&self) -> bool {
        false
    }
    fn translate<'a>(
        &'a self,
        req: &'a TranslationRequest,
    ) -> BoxFuture<'a, Result<TranslationResponse, TranslationError>>;
}

/// Run a provider with the mandatory guards: length cap + hard timeout. A transient
/// failure (dropped connection, overloaded server) is retried once if the same
/// overall time budget still allows it; the total never exceeds the timeout.
pub async fn execute(
    provider: &dyn TranslationProvider,
    req: &TranslationRequest,
) -> Result<TranslationResponse, TranslationError> {
    if req.text.chars().count() > MAX_TEXT_CHARS {
        return Err(TranslationError::TextTooLong);
    }
    let budget = Duration::from_millis(req.timeout_ms.clamp(500, DEFAULT_TIMEOUT_MS));
    let deadline = tokio::time::Instant::now() + budget;
    match attempt(provider, req, budget).await {
        Err(e) if e.is_transient() => {
            let left = deadline.saturating_duration_since(tokio::time::Instant::now());
            if left < MIN_RETRY_BUDGET {
                return Err(e);
            }
            tokio::time::sleep(RETRY_PAUSE).await;
            attempt(provider, req, left - RETRY_PAUSE).await
        }
        other => other,
    }
}

/// Like `execute`, without the retry: used when a backup connection is waiting,
/// where switching to it is faster than trying the failing one again.
pub async fn execute_once(
    provider: &dyn TranslationProvider,
    req: &TranslationRequest,
) -> Result<TranslationResponse, TranslationError> {
    if req.text.chars().count() > MAX_TEXT_CHARS {
        return Err(TranslationError::TextTooLong);
    }
    attempt(provider, req, Duration::from_millis(req.timeout_ms.clamp(500, DEFAULT_TIMEOUT_MS))).await
}

async fn attempt(
    provider: &dyn TranslationProvider,
    req: &TranslationRequest,
    timeout: Duration,
) -> Result<TranslationResponse, TranslationError> {
    match tokio::time::timeout(timeout, provider.translate(req)).await {
        Ok(Ok(mut resp)) => {
            resp.translated_text = if provider.is_llm() {
                parse::clean_output(&resp.translated_text)
            } else {
                sanitize_text(&resp.translated_text)
            };
            if resp.translated_text.is_empty() {
                return Err(TranslationError::ProviderError("empty_output".into()));
            }
            Ok(resp)
        }
        Ok(Err(e)) => Err(e),
        Err(_) => Err(TranslationError::Timeout),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Slow;
    impl TranslationProvider for Slow {
        fn id(&self) -> &'static str {
            "slow"
        }
        fn translate<'a>(
            &'a self,
            _req: &'a TranslationRequest,
        ) -> BoxFuture<'a, Result<TranslationResponse, TranslationError>> {
            Box::pin(async {
                tokio::time::sleep(Duration::from_secs(30)).await;
                Err(TranslationError::NetworkError)
            })
        }
    }

    fn req(text: &str, timeout_ms: u64) -> TranslationRequest {
        TranslationRequest {
            text: text.into(),
            source_lang: None,
            target_lang: Lang::Vi,
            game_tone: true,
            game: String::new(),
            glossary: Vec::new(),
            timeout_ms,
        }
    }

    #[tokio::test(start_paused = true)]
    async fn times_out() {
        let r = execute(&Slow, &req("hello", 5000)).await;
        assert_eq!(r, Err(TranslationError::Timeout));
    }

    #[tokio::test]
    async fn rejects_too_long() {
        let r = execute(&mock::MockProvider, &req(&"a".repeat(501), 5000)).await;
        assert_eq!(r, Err(TranslationError::TextTooLong));
    }

    #[tokio::test]
    async fn mock_is_deterministic_and_cleaned() {
        let a = execute(&mock::MockProvider, &req("  你好  ", 5000)).await.unwrap();
        let b = execute(&mock::MockProvider, &req("  你好  ", 5000)).await.unwrap();
        assert_eq!(a, b);
        assert_eq!(a.provider_id, "mock");
        assert!(a.translated_text.contains("你好"));
    }

    /// Returns a fixed raw output, as an LLM or as classic MT.
    struct Fixed(&'static str, bool);
    impl TranslationProvider for Fixed {
        fn id(&self) -> &'static str {
            "fixed"
        }
        fn is_llm(&self) -> bool {
            self.1
        }
        fn translate<'a>(
            &'a self,
            _req: &'a TranslationRequest,
        ) -> BoxFuture<'a, Result<TranslationResponse, TranslationError>> {
            Box::pin(async move {
                Ok(TranslationResponse { translated_text: self.0.into(), detected_source: None, provider_id: "fixed".into() })
            })
        }
    }

    #[tokio::test]
    async fn llm_cleanup_only_for_llm_providers() {
        let raw = "\"GG\"\u{200B}";
        let mt = execute(&Fixed(raw, false), &req("x y", 5000)).await.unwrap();
        assert_eq!(mt.translated_text, "\"GG\"");
        let llm = execute(&Fixed(raw, true), &req("x y", 5000)).await.unwrap();
        assert_eq!(llm.translated_text, "GG");
        let mt = execute(&Fixed("Dịch: tiếp", false), &req("x y", 5000)).await.unwrap();
        assert_eq!(mt.translated_text, "Dịch: tiếp");
    }

    #[test]
    fn error_codes_are_stable() {
        assert_eq!(TranslationError::SecretStore.code(), "secret_store");
        assert_eq!(TranslationError::MissingApiKey.code(), "missing_api_key");
        assert_eq!(TranslationError::ProviderError("http_500".into()).detail(), Some("http_500"));
        let v = serde_json::to_value(TranslationError::RateLimited(None)).unwrap();
        assert_eq!(v["kind"], "rate_limited");
        assert_eq!(TranslationError::RateLimited(Some("42".into())).detail(), Some("42"));
        assert_eq!(TranslationError::QuotaExhausted.code(), "quota_exhausted");
    }

    /// Fails with `first` on the first call, then succeeds.
    struct Flaky(std::sync::atomic::AtomicU32, TranslationError);
    impl TranslationProvider for Flaky {
        fn id(&self) -> &'static str {
            "flaky"
        }
        fn translate<'a>(
            &'a self,
            _req: &'a TranslationRequest,
        ) -> BoxFuture<'a, Result<TranslationResponse, TranslationError>> {
            Box::pin(async move {
                if self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
                    return Err(self.1.clone());
                }
                Ok(TranslationResponse { translated_text: "ok".into(), detected_source: None, provider_id: "flaky".into() })
            })
        }
    }

    #[tokio::test(start_paused = true)]
    async fn retries_transient_failures_once() {
        let p = Flaky(Default::default(), TranslationError::ProviderError("http_503".into()));
        assert_eq!(execute(&p, &req("x y", 5000)).await.unwrap().translated_text, "ok");
        assert_eq!(p.0.load(std::sync::atomic::Ordering::SeqCst), 2);
        // Not transient: no retry, error surfaces immediately.
        let p = Flaky(Default::default(), TranslationError::InvalidApiKey);
        assert_eq!(execute(&p, &req("x y", 5000)).await, Err(TranslationError::InvalidApiKey));
        assert_eq!(p.0.load(std::sync::atomic::Ordering::SeqCst), 1);
        // Not enough budget left for a retry.
        let p = Flaky(Default::default(), TranslationError::NetworkError);
        assert_eq!(execute(&p, &req("x y", 1000)).await, Err(TranslationError::NetworkError));
        // A backup is waiting: no retry, fail over at once.
        let p = Flaky(Default::default(), TranslationError::NetworkError);
        assert_eq!(execute_once(&p, &req("x y", 5000)).await, Err(TranslationError::NetworkError));
        assert_eq!(p.0.load(std::sync::atomic::Ordering::SeqCst), 1);
    }
}
