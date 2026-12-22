//! Shared HTTPS client + safe response reading.

use super::{TranslationError, parse::map_status};
use reqwest::{Client, Response, Url};
use std::time::Duration;

/// Upper bound for any provider response body.
const MAX_BODY_BYTES: usize = 256 * 1024;

/// HTTPS-only client with OS certificate validation (SChannel), no redirects
/// (credentials are never forwarded), and a hard timeout.
pub fn build_client() -> Result<Client, TranslationError> {
    Client::builder()
        .https_only(true)
        .timeout(Duration::from_millis(super::DEFAULT_TIMEOUT_MS))
        .connect_timeout(Duration::from_millis(3000))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("ZeroConflictTranslator/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| TranslationError::ProviderError("client_init".into()))
}

/// Client for an AI gateway running on this PC (OmniRoute, LiteLLM, ...) over plain
/// `http://localhost`. Used only after `validate_endpoint` confirmed a loopback
/// host; no redirects, so traffic can never be bounced off the machine.
pub fn build_local_client() -> Result<Client, TranslationError> {
    Client::builder()
        .timeout(Duration::from_millis(super::DEFAULT_TIMEOUT_MS))
        // A server on this PC accepts in milliseconds; when it is not running,
        // Windows retries a refused connection for seconds. Give up early.
        .connect_timeout(Duration::from_millis(700))
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .user_agent(concat!("ZeroConflictTranslator/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| TranslationError::ProviderError("client_init".into()))
}

/// Fixed API origin to pre-connect for a provider (no key, no body).
pub fn warm_up_origin(provider_id: &str) -> Option<&'static str> {
    match provider_id {
        "gemini" => Some("https://generativelanguage.googleapis.com/"),
        "google_cloud" => Some("https://translation.googleapis.com/"),
        _ => None,
    }
}

/// Origins to pre-connect for a machine-translation connection (direct
/// typing's live line). A DeepL key may be Free or Pro: both hosts.
pub fn machine_warm_up_origins(provider_id: &str) -> &'static [&'static str] {
    match provider_id {
        "google_cloud" => &["https://translation.googleapis.com/"],
        "deepl" => &["https://api-free.deepl.com/", "https://api.deepl.com/"],
        _ => &[],
    }
}

/// Open the DNS/TCP/TLS connection ahead of the first translation so it lands in
/// the client's pool. Sends a bare HEAD without credentials; the result is ignored.
pub async fn warm_up(client: Client, origin: &'static str) {
    let _ = client.head(origin).send().await;
}

/// Map transport errors without leaking URLs (which never contain keys anyway).
pub fn map_reqwest_error(e: &reqwest::Error) -> TranslationError {
    // A connect timeout is "can't reach the server", not "server too slow".
    if e.is_connect() {
        TranslationError::NetworkError
    } else if e.is_timeout() {
        TranslationError::Timeout
    } else if e.is_request() {
        TranslationError::NetworkError
    } else if e.is_decode() || e.is_body() {
        TranslationError::ProviderError("bad_response".into())
    } else {
        TranslationError::NetworkError
    }
}

/// Read a bounded body; non-2xx statuses become typed errors.
pub async fn read_json(resp: Response) -> Result<serde_json::Value, TranslationError> {
    let status = resp.status().as_u16();
    let mut resp = resp;
    let mut body: Vec<u8> = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| map_reqwest_error(&e))? {
        if body.len() + chunk.len() > MAX_BODY_BYTES {
            return Err(TranslationError::ProviderError("response_too_large".into()));
        }
        body.extend_from_slice(&chunk);
    }
    if !(200..300).contains(&status) {
        // Only used for classification, never stored or displayed.
        let hint = String::from_utf8_lossy(&body[..body.len().min(8192)]).to_string();
        return Err(map_status(status, &hint));
    }
    serde_json::from_slice(&body).map_err(|_| TranslationError::ProviderError("bad_json".into()))
}

/// `http://` to this PC only: localhost, 127.0.0.1 or ::1.
pub fn is_loopback(url: &Url) -> bool {
    // The URL parser already lower-cases hosts and normalizes IP literals.
    matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))
}

/// Validate a user-supplied endpoint: HTTPS (or plain HTTP to a gateway on this
/// PC), has host, no embedded credentials, no query or fragment.
pub fn validate_endpoint(raw: &str) -> Result<Url, TranslationError> {
    let url = Url::parse(raw.trim()).map_err(|_| TranslationError::InvalidConfig("endpoint_invalid".into()))?;
    match url.scheme() {
        "https" => {}
        "http" if is_loopback(&url) => {}
        _ => return Err(TranslationError::InvalidConfig("endpoint_not_https".into())),
    }
    if url.host_str().is_none_or(str::is_empty) {
        return Err(TranslationError::InvalidConfig("endpoint_invalid".into()));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(TranslationError::InvalidConfig("endpoint_has_credentials".into()));
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(TranslationError::InvalidConfig("endpoint_invalid".into()));
    }
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_validation() {
        assert!(validate_endpoint("https://api.openai.com/v1").is_ok());
        assert!(validate_endpoint("https://openrouter.ai/api/v1/").is_ok());
        assert_eq!(
            validate_endpoint("http://api.openai.com/v1").unwrap_err(),
            TranslationError::InvalidConfig("endpoint_not_https".into())
        );
        assert!(validate_endpoint("https://user:pass@host/v1").is_err());
        assert!(validate_endpoint("https://host/v1?key=abc").is_err());
        assert!(validate_endpoint("not a url").is_err());
        assert!(validate_endpoint("file:///c:/x").is_err());
    }

    #[test]
    fn plain_http_only_to_this_pc() {
        for ok in ["http://localhost:20128/v1", "http://127.0.0.1:20128/v1", "http://[::1]:20128/v1"] {
            assert!(validate_endpoint(ok).is_ok(), "{ok}");
        }
        for bad in [
            "http://192.168.1.10:20128/v1",
            "http://localhost.evil.com/v1",
            "http://127.0.0.2/v1",
            "http://user:pw@localhost:20128/v1",
        ] {
            assert!(validate_endpoint(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn clients_build() {
        assert!(build_client().is_ok());
        assert!(build_local_client().is_ok());
    }
}
