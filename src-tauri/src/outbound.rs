//! Flow B (outbound): Quick-Input text -> provider -> clipboard (anti-loop registered).

use crate::app_state::{AppState, LockExt, log_error};
use crate::core::filters::SkipReason;
use crate::core::lang::Lang;
use crate::core::pipeline::prepare_outbound;
use crate::core::router::{Direction, target_cycle};
use crate::platform::clipboard;
use crate::providers::{DEFAULT_TIMEOUT_MS, TranslationRequest, execute};
use crate::{health, tray};
use serde::Serialize;
use std::time::Instant;
use tauri::{AppHandle, Manager};
use zeroize::Zeroize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OutboundError {
    pub code: String,
    pub detail: Option<String>,
}

impl OutboundError {
    pub fn new(code: &str) -> Self {
        Self { code: code.into(), detail: None }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmitResult {
    pub translated: String,
    pub target_badge: String,
}

/// Register in the anti-loop guard FIRST, then write the clipboard. If the write
/// fails, the registration is undone (a manual copy of that text must still work).
pub fn copy_with_guard(app: &AppHandle, text: &str) -> Result<(), OutboundError> {
    let state = app.state::<AppState>();
    state.anti_loop.guard().register(text, Instant::now());
    clipboard::write_text(text).map_err(|_| {
        state.anti_loop.guard().forget(text);
        OutboundError::new("clipboard_failed")
    })
}

/// `text` is borrowed: the caller owns (and wipes) the only copy of the raw input.
/// The bar closing (Esc, click-away) bumps `outbound_seq`, so a response that
/// arrives afterwards is "stale" and touches neither the clipboard nor the draft.
pub async fn submit(app: &AppHandle, text: &str, target: Lang) -> Result<SubmitResult, OutboundError> {
    let state = app.state::<AppState>();
    let s = state.settings_snapshot();
    if !target_cycle(&s.enabled_target_langs, s.native_lang).contains(&target) {
        return Err(OutboundError::new("invalid_target"));
    }
    let prepared = prepare_outbound(text, s.native_lang, target).map_err(|e| match e {
        SkipReason::Empty | SkipReason::TooShort => OutboundError::new("empty"),
        SkipReason::TooLong => OutboundError::new("text_too_long"),
        SkipReason::Sensitive(_) => OutboundError::new("sensitive_blocked"),
        _ => OutboundError::new("unknown"),
    })?;
    if target != s.target_lang {
        tray::set_target(app, target);
    }
    let id = state.outbound_seq.next();

    let cached = state.cache.guard().get(&prepared.text, target);
    let translated = if let Some(hit) = cached {
        hit.translated.clone()
    } else {
        let provider = health::check_cooldown(app).and_then(|()| state.provider()).map_err(|e| {
            log_error(e.code(), s.active_provider.id());
            health::record(app, Err(&e));
            OutboundError { code: e.code().into(), detail: e.detail().map(str::to_string) }
        })?;
        let req = TranslationRequest {
            text: prepared.text.clone(),
            source_lang: prepared.route.source,
            target_lang: target,
            game_tone: true,
            timeout_ms: DEFAULT_TIMEOUT_MS,
        };
        let started = Instant::now();
        let result = execute(provider.as_ref(), &req).await;
        health::record(app, result.as_ref().map(|_| started.elapsed()));
        let resp = result.map_err(|e| {
            log_error(e.code(), provider.id());
            OutboundError { code: e.code().into(), detail: e.detail().map(str::to_string) }
        })?;
        state.cache.guard().put(
            &prepared.text,
            target,
            crate::core::cache::CachedTranslation {
                translated: resp.translated_text.clone(),
                detected_source: Some(s.native_lang),
                provider_id: resp.provider_id.clone(),
            },
        );
        resp.translated_text.clone()
    };
    if !state.outbound_seq.is_latest(id) {
        return Err(OutboundError::new("stale"));
    }

    copy_with_guard(app, &translated)?;
    state
        .history
        .guard()
        .push(Direction::Outbound, s.native_lang.badge(), target, &prepared.text, &translated);
    state.quick_input.guard().draft.zeroize();
    tray::refresh(app);
    Ok(SubmitResult { translated, target_badge: target.badge().into() })
}
