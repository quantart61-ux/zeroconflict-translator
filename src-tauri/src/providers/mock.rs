//! Deterministic offline provider for tests and Settings preview.

use super::{BoxFuture, TranslationError, TranslationProvider, TranslationRequest, TranslationResponse};

pub struct MockProvider;

impl TranslationProvider for MockProvider {
    fn id(&self) -> &'static str {
        "mock"
    }

    fn translate<'a>(
        &'a self,
        req: &'a TranslationRequest,
    ) -> BoxFuture<'a, Result<TranslationResponse, TranslationError>> {
        Box::pin(async move {
            Ok(TranslationResponse {
                translated_text: format!("[{}] {}", req.target_lang.badge(), req.text.trim()),
                detected_source: req.source_lang,
                provider_id: "mock".into(),
            })
        })
    }
}
