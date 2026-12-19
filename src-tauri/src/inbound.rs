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

/// Abort the in-flight inbound request, if any.
fn abort_inflight(state: &AppState) {
    if let Some(prev) = state.inbound_task.guard().take() {
        prev.abort();
    }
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
    }

    let Ok(prepared) = prepare_inbound(&captured.text, s.native_lang, s.toast_max_chars, s.strip_chat_prefix) else {
        return; // filtered/native: skip silently
    };
    let target = prepared.route.target;
    let source_badge = prepared.detected.badge().to_string();
    let id = state.inbound_seq.next();

    // Cache hit: instant, no network. The older in-flight request is now stale:
    // cancel it so it stops spending provider quota.
    let cached = state.cache.guard().get(&prepared.text, target);
    if let Some(hit) = cached {
        abort_inflight(&state);
        let badge = hit.detected_source.map(|l| l.badge().to_string()).unwrap_or(source_badge);
        state.history.guard().push(Direction::Inbound, &badge, target, &prepared.text, &hit.translated);
        toast::show_translation(app, &badge, target.badge(), &hit.translated, &hit.provider_id);
        follow_sender(app, hit.detected_source.or(prepared.detected.confident_lang()));
        tray::refresh(app);
        return;
    }

    let app2 = app.clone();
    let task = tauri::async_runtime::spawn(async move {
        let state = app2.state::<AppState>();
        let result = translate::translate(&app2, &prepared.text, prepared.route.source, target).await;
        if !state.inbound_seq.is_latest(id) {
            return; // a newer inbound request superseded this one
        }
        match result {
            Ok(resp) => {
                // Already in the native language: stay quiet. Either the output equals
                // the input, or the provider detected the native language itself (e.g.
                // Vietnamese typed without diacritics, returned with diacritics added).
                let detected_native = resp.detected_source.is_some_and(|d| same_language(d, target));
                if detected_native || normalize(&resp.translated_text) == normalize(&prepared.text) {
                    return;
                }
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
                toast::show_translation(&app2, &badge, target.badge(), &resp.translated_text, &resp.provider_id);
                follow_sender(&app2, resp.detected_source.or(prepared.detected.confident_lang()));
                tray::refresh(&app2);
            }
            Err(e) => {
                let detail = translate::user_detail(&e);
                toast::show_error(&app2, &source_badge, target.badge(), e.code(), detail.as_deref(), "");
            }
        }
    });
    // Cancel the previous in-flight inbound request (stale).
    if let Some(prev) = state.inbound_task.guard().replace(task) {
        prev.abort();
    }
}
