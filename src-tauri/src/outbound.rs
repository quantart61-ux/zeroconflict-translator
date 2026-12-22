//! Flow B: the Quick-Input bar, both ways.
//! - Send: the user's own message -> provider -> clipboard (anti-loop registered),
//!   then (optional) a back-translation shown in the toast so the user can check it.
//! - Read: someone else's message pasted into the bar -> its meaning in the user's
//!   language, shown in the bar; the reply language follows the sender's.

use crate::app_state::{AppState, LockExt};
use crate::core::cache::CachedTranslation;
use crate::core::fast_tier;
use crate::core::filters::SkipReason;
use crate::core::lang::Lang;
use crate::core::pipeline::{Prepared, prepare_outbound};
use crate::core::router::{BarMode, Direction, bar_mode, reply_lang, route_inbound, target_cycle};
use crate::core::settings::Settings;
use crate::platform::clipboard;
use crate::translate::{GameContext, Tier};
use crate::{toast, translate, tray};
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

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SubmitMode {
    /// Translated and copied, ready to paste into the game.
    Sent,
    /// A pasted message, translated into the user's language (nothing copied).
    Read,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmitResult {
    pub mode: SubmitMode,
    pub translated: String,
    /// Language of the text translated (`Read`: the sender's).
    pub source_badge: String,
    pub target_badge: String,
    /// Target for the next message (after `Read`, possibly the sender's language).
    pub target_lang: Lang,
    /// Sent from the offline lexicon, without an API call.
    pub offline: bool,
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

fn to_error(e: &crate::providers::TranslationError) -> OutboundError {
    OutboundError { code: e.code().into(), detail: translate::user_detail(e) }
}

/// Translate with the RAM cache in front. Returns (text, detected source).
async fn cached_translate(
    app: &AppHandle,
    text: &str,
    source: Option<Lang>,
    target: Lang,
) -> Result<(String, Option<Lang>), OutboundError> {
    cached_translate_in(app, text, source, target, &GameContext::default(), Tier::Any).await
}

/// The cache key includes the game context: the same words can be different
/// terms in another game.
async fn cached_translate_in(
    app: &AppHandle,
    text: &str,
    source: Option<Lang>,
    target: Lang,
    ctx: &GameContext,
    tier: Tier,
) -> Result<(String, Option<Lang>), OutboundError> {
    let state = app.state::<AppState>();
    let context = cache_context(ctx, tier);
    let hit = state.cache.guard().get_in(text, target, &context).map(|h| (h.translated.clone(), h.detected_source));
    if let Some((t, d)) = hit {
        return Ok((t, d.or(source)));
    }
    let resp = translate::translate_tier(app, text, source, target, ctx, tier).await.map_err(|e| to_error(&e))?;
    let detected = resp.detected_source.or(source);
    state.cache.guard().put_in(
        text,
        target,
        &context,
        CachedTranslation {
            translated: resp.translated_text.clone(),
            detected_source: detected,
            provider_id: resp.provider_id.clone(),
        },
    );
    Ok((resp.translated_text.clone(), detected))
}

/// AI sentence for text the user is still typing (bar or direct typing), once
/// they pause. Same preparation and RAM cache as `submit`, so pressing Enter on
/// the same text afterwards costs nothing. Nothing is copied or kept in history.
/// `native` is the language typed (direct typing is always Vietnamese).
/// The bar asks only when "Ask the AI" is on (it costs a call per pause).
pub async fn refine(app: &AppHandle, text: &str, native: Lang, target: Lang) -> Result<String, OutboundError> {
    if !app.state::<AppState>().settings_snapshot().ai_refine {
        return Err(OutboundError::new("refine_off"));
    }
    // The bar keeps the user's whole connection order (unchanged behaviour).
    tiered_in(app, text, native, target, &GameContext::default(), Tier::Any).await
}

/// Direct typing: the AI is how whole sentences are translated (2026-12-21
/// review), so it is always asked while direct typing is on, with the game
/// the user types into. The user turned direct typing on themselves.
/// Only AI connections answer here: a machine translation is the ◆ line.
pub async fn refine_in(app: &AppHandle, text: &str, native: Lang, target: Lang, ctx: &GameContext) -> Result<String, OutboundError> {
    tiered_in(app, text, native, target, ctx, Tier::Ai).await
}

/// Direct typing's live line (◆): the same sentence through the user's
/// machine-translation connection (DeepL, Google Cloud), which answers in a
/// few hundred ms. Same preparation, filters and RAM cache as the AI tier.
pub async fn machine_in(app: &AppHandle, text: &str, native: Lang, target: Lang, ctx: &GameContext) -> Result<String, OutboundError> {
    tiered_in(app, text, native, target, ctx, Tier::Machine).await
}

async fn tiered_in(app: &AppHandle, text: &str, native: Lang, target: Lang, ctx: &GameContext, tier: Tier) -> Result<String, OutboundError> {
    let prepared = prepare_outbound(text, native, target).map_err(|e| match e {
        SkipReason::Empty | SkipReason::TooShort => OutboundError::new("empty"),
        SkipReason::TooLong => OutboundError::new("text_too_long"),
        SkipReason::Sensitive(_) => OutboundError::new("sensitive_blocked"),
        _ => OutboundError::new("unknown"),
    })?;
    Ok(cached_translate_in(app, &prepared.text, prepared.route.source, target, ctx, tier).await?.0)
}

/// Cache key part for a game context (empty without one). A machine
/// translation is kept apart from the AI sentence for the same text.
fn cache_context(ctx: &GameContext, tier: Tier) -> String {
    let base = if ctx.name.is_empty() && ctx.glossary.is_empty() {
        String::new()
    } else {
        let terms: Vec<String> = ctx.glossary.iter().map(|(vi, en)| format!("{vi}={en}")).collect();
        format!("{}|{}", ctx.name, terms.join(";"))
    };
    if tier == Tier::Machine { format!("~mt|{base}") } else { base }
}

/// `text` is borrowed: the caller owns (and wipes) the only copy of the raw input.
/// `pasted`: the text arrived by paste (helps tell a pasted English message from
/// the user typing). The bar closing (Esc, click-away) bumps `outbound_seq`, so a
/// response that arrives afterwards is "stale" and touches neither the clipboard
/// nor the draft.
/// `force_ai`: skip the offline fast tier (Shift+Enter).
pub async fn submit(
    app: &AppHandle,
    text: &str,
    target: Lang,
    pasted: bool,
    force_ai: bool,
) -> Result<SubmitResult, OutboundError> {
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
    match bar_mode(&prepared.text, prepared.detected, s.native_lang, pasted) {
        BarMode::Read => read(app, &s, &prepared, target).await,
        BarMode::Send => send(app, &s, &prepared, target, force_ai).await,
    }
}

async fn send(
    app: &AppHandle,
    s: &Settings,
    prepared: &Prepared,
    target: Lang,
    force_ai: bool,
) -> Result<SubmitResult, OutboundError> {
    let state = app.state::<AppState>();
    if target != s.target_lang {
        tray::set_target(app, target);
    }
    let id = state.outbound_seq.next();
    // Fast tier: every word known -> send the sentence the bar showed, offline.
    let game = state.quick_input.guard().game;
    let fast = if force_ai { None } else { fast_tier::view(&prepared.text, s.native_lang, target, s.fast_translate, game) };
    let (translated, offline) = match fast {
        Some(v) if v.complete => (v.text, true),
        _ => (cached_translate(app, &prepared.text, prepared.route.source, target).await?.0, false),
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
    // The offline sentence came from a word list the user just read: no need
    // to spend an API call translating it back.
    if s.back_translate && !offline {
        spawn_back_translation(app, translated.clone(), target, s.native_lang);
    }
    Ok(SubmitResult {
        mode: SubmitMode::Sent,
        translated,
        source_badge: s.native_lang.badge().into(),
        target_badge: target.badge().into(),
        target_lang: target,
        offline,
    })
}

async fn read(app: &AppHandle, s: &Settings, prepared: &Prepared, target: Lang) -> Result<SubmitResult, OutboundError> {
    let state = app.state::<AppState>();
    let native = s.native_lang;
    // Same source hint as a copied message: only script-certain languages.
    let source = route_inbound(prepared.detected, native).ok().and_then(|r| r.source);
    let id = state.outbound_seq.next();
    let (meaning, detected) = cached_translate(app, &prepared.text, source, native).await?;
    if !state.outbound_seq.is_latest(id) {
        return Err(OutboundError::new("stale"));
    }
    let detected = detected.or(prepared.detected.confident_lang());
    let badge = detected.map_or(prepared.detected.badge(), Lang::badge);
    state.history.guard().push(Direction::Inbound, badge, native, &prepared.text, &meaning);

    let mut next = target;
    if s.reply_follows_sender
        && let Some(l) = reply_lang(detected, &target_cycle(&s.enabled_target_langs, native))
    {
        next = l;
        if l != s.target_lang {
            tray::set_target(app, l);
        }
    }
    state.quick_input.guard().draft.zeroize();
    tray::refresh(app);
    Ok(SubmitResult {
        mode: SubmitMode::Read,
        translated: meaning,
        source_badge: badge.into(),
        target_badge: next.badge().into(),
        target_lang: next,
        offline: false,
    })
}

/// Translate the copied message back into the user's language and show both in
/// the toast. Runs after the bar has closed, so sending is never slowed down.
/// Costs one more request (cached for repeats).
fn spawn_back_translation(app: &AppHandle, translated: String, from: Lang, native: Lang) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let back = cached_translate(&app, &translated, Some(from), native).await.ok().map(|(t, _)| t);
        toast::show_sent(&app, native.badge(), from.badge(), &translated, back.as_deref());
    });
}
