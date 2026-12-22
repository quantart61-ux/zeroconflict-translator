//! Flow A (inbound): clipboard text -> guards -> cache/provider -> toast.
//! Never writes to the clipboard.

use crate::app_state::{AppState, LockExt};
use crate::core::anti_loop::hash_text;
use crate::core::cache::{CachedTranslation, normalize};
use crate::core::input_source::{CapturedText, InputEvent};
use crate::core::lang::Lang;
use crate::core::pipeline::prepare_inbound;
use crate::core::router::{Direction, reply_lang, target_cycle};
use crate::core::settings::TriggerMode;
use crate::core::toast_track::MAX_INFLIGHT;
use crate::{toast, translate, tray};
use std::sync::atomic::Ordering;
use std::time::Duration;
use tauri::{AppHandle, Manager};

/// Same language group (both Chinese scripts count as one, like the router does).
fn same_language(a: Lang, b: Lang) -> bool {
    a == b || (a.is_chinese() && b.is_chinese())
}

/// After reading a message, answer in its language (if the user sends in it).
fn follow_sender(app: &AppHandle, source: Option<Lang>) {
    let s = app.state::<AppState>().settings_snapshot();
    if !s.reply_follows_sender {
        return;
    }
    if let Some(l) = reply_lang(source, &target_cycle(&s.enabled_target_langs, s.native_lang))
        && l != s.target_lang
    {
        tray::set_target(app, l);
    }
}

/// Entry point for every input-source event (clipboard-listener thread).
pub fn on_input(app: &AppHandle, ev: InputEvent) {
    match ev {
        InputEvent::Captured(captured) => on_captured(app, &captured),
        // Clipboard changed to something we skipped: a pending first copy no longer
        // forms a pair with the next one.
        InputEvent::Skipped { .. } => app.state::<AppState>().double_copy.guard().reset(),
    }
}

/// Cancel translations older than `id`: once `id` is on screen they can never be shown.
fn cancel_older(state: &AppState, id: u64) {
    state.inbound_tasks.guard().retain(|(task_id, task)| {
        let keep = *task_id >= id;
        if !keep {
            task.abort();
        }
        keep
    });
}

/// May the answer for `id` go on screen? Also says whether a newer copy is still
/// being translated (the card then shows a small "translating" mark).
fn claim_screen(state: &AppState, id: u64) -> Option<bool> {
    let mut gate = state.inbound_gate.guard();
    gate.try_show(id).then(|| gate.newer_pending(id))
}
/// Called for every captured text. Cheap; the network part runs on the async runtime.
pub fn on_captured(app: &AppHandle, captured: &CapturedText) {
    let state = app.state::<AppState>();
    if state.paused.load(Ordering::SeqCst) {
        return;
    }
    let now = captured.captured_at;
    if state.anti_loop.guard().is_self_generated(&captured.text, now) {
        return;
    }
    let s = state.settings_snapshot();
    if s.trigger_mode == TriggerMode::DoubleCopy {
        let mut dc = state.double_copy.guard();
        dc.set_window(Duration::from_millis(s.double_copy_window_ms));
        if !dc.on_update(hash_text(&captured.text), now) {
            return;
        }
    } else if !state.double_copy.guard().on_single(hash_text(&captured.text), now) {
        return;
    }

    let Ok(prepared) = prepare_inbound(&captured.text, s.native_lang, s.toast_max_chars, s.strip_chat_prefix) else {
        return; // filtered/native: skip silently
    };
    translate_prepared(app, prepared);
}

/// Text read from the user's screen region (one press of the region hotkey).
/// Unlike a copy, the user asked explicitly: always say what happened.
pub fn on_region_text(app: &AppHandle, lines: &[String]) {
    let s = app.state::<AppState>().settings_snapshot();
    let (native, target) = (s.native_lang.badge(), s.target_lang.badge());
    let text = crate::core::region::tail_within(lines, s.toast_max_chars);
    if text.trim().is_empty() {
        toast::show_error(app, target, native, "ocr_no_text", None, "ocr");
        return;
    }
    // Several speakers per region: keep every "[Guild] Name:" so the reader knows
    // who said what (the prefix cleaner is for one copied message).
    match prepare_inbound(&text, s.native_lang, s.toast_max_chars, false) {
        Ok(prepared) => translate_prepared(app, prepared),
        Err(skip) => {
            use crate::core::filters::SkipReason;
            use crate::core::pipeline::InboundSkip;
            use crate::core::router::RouteSkip;
            let code = match skip {
                InboundSkip::Route(RouteSkip::AlreadyNative) => "ocr_already_native",
                InboundSkip::Filter(SkipReason::Sensitive(_)) => "sensitive_blocked",
                _ => "ocr_no_text",
            };
            toast::show_error(app, target, native, code, None, "ocr");
        }
    }
}

/// Translate text that passed the filters and show it (cache first).
fn translate_prepared(app: &AppHandle, prepared: crate::core::pipeline::Prepared) {
    let state = app.state::<AppState>();
    let target = prepared.route.target;
    let source_badge = prepared.detected.badge().to_string();
    let id = state.inbound_gate.guard().request();

    // Cache hit: instant, no network. Older requests are now pointless: cancel them.
    let cached = state.cache.guard().get(&prepared.text, target);
    if let Some(hit) = cached {
        let Some(busy) = claim_screen(&state, id) else { return };
        cancel_older(&state, id);
        let badge = hit.detected_source.map(|l| l.badge().to_string()).unwrap_or(source_badge);
        state.history.guard().push(Direction::Inbound, &badge, target, &prepared.text, &hit.translated);
        toast::show_translation(app, &badge, target.badge(), &hit.translated, &hit.provider_id, busy);
        follow_sender(app, hit.detected_source.or(prepared.detected.confident_lang()));
        tray::refresh(app);
        return;
    }

    // Answer on screen within a few ms: a "translating" mark (or card) until the
    // translation arrives (~1 s), so a double copy always feels registered.
    toast::show_pending(app, &source_badge, target.badge());

    let app2 = app.clone();
    let task = tauri::async_runtime::spawn(async move {
        let state = app2.state::<AppState>();
        let result = translate::translate(&app2, &prepared.text, prepared.route.source, target).await;
        // Not cancelled on a newer copy (that starved the popup when copies came
        // faster than answers): each answer shows unless a newer one already did.
        let shown = match &result {
            Ok(resp) => {
                // Already in the native language: stay quiet. Either the output equals
                // the input, or the provider detected the native language itself (e.g.
                // Vietnamese typed without diacritics, returned with diacritics added).
                let detected_native = resp.detected_source.is_some_and(|d| same_language(d, target));
                if detected_native || normalize(&resp.translated_text) == normalize(&prepared.text) {
                    None
                } else {
                    claim_screen(&state, id)
                }
            }
            Err(_) => claim_screen(&state, id),
        };
        state.inbound_tasks.guard().retain(|(task_id, _)| *task_id != id);
        let Some(busy) = shown else {
            if !state.inbound_gate.guard().newer_pending(id) {
                toast::clear_pending(&app2);
            }
            return;
        };
        cancel_older(&state, id);
        match result {
            Ok(resp) => {
                let badge = resp.detected_source.map(|l| l.badge().to_string()).unwrap_or(source_badge);
                state.cache.guard().put(
                    &prepared.text,
                    target,
                    CachedTranslation {
                        translated: resp.translated_text.clone(),
                        detected_source: resp.detected_source,
                        provider_id: resp.provider_id.clone(),
                    },
                );
                state.history.guard().push(Direction::Inbound, &badge, target, &prepared.text, &resp.translated_text);
                toast::show_translation(&app2, &badge, target.badge(), &resp.translated_text, &resp.provider_id, busy);
                follow_sender(&app2, resp.detected_source.or(prepared.detected.confident_lang()));
                tray::refresh(&app2);
            }
            Err(e) => {
                let detail = translate::user_detail(&e);
                toast::show_error(&app2, &source_badge, target.badge(), e.code(), detail.as_deref(), "");
            }
        }
    });
    // Keep at most MAX_INFLIGHT; the oldest beyond that could only be overtaken.
    let mut tasks = state.inbound_tasks.guard();
    tasks.push((id, task));
    while tasks.len() > MAX_INFLIGHT {
        let (_, oldest) = tasks.remove(0);
        oldest.abort();
    }
}