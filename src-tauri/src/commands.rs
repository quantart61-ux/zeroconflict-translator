//! Thin IPC layer. Every command validates its caller window (defense in depth on
//! top of Capabilities) and its inputs, then delegates to the modules above.

use crate::app_state::{AppState, LockExt, RwExt};
use crate::core::hotkey::{Hotkey, HotkeyError, HotkeyWarning};
use crate::core::lang::Lang;
use crate::core::settings::{ProviderKind, Settings};
use crate::hotkeys::{self, HotkeyReport};
use crate::outbound::{self, OutboundError, SubmitResult};
use crate::providers::http::validate_https_endpoint;
use crate::providers::{DEFAULT_TIMEOUT_MS, TranslationRequest, execute};
use crate::windows::{QUICK_INPUT, QuickInputOpenPayload, SETTINGS, TOAST};
use crate::{toast, tray, windows};
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use tauri_plugin_autostart::ManagerExt;
use zeroize::{Zeroize, Zeroizing};

type CmdResult<T> = Result<T, OutboundError>;

fn ensure(window: &WebviewWindow, label: &str) -> CmdResult<()> {
    if window.label() == label { Ok(()) } else { Err(OutboundError::new("forbidden")) }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    pub settings: Settings,
    pub key_status: BTreeMap<String, bool>,
    pub paused: bool,
    pub version: String,
    pub hotkeys: HotkeyReport,
    pub health: crate::core::health::HealthStatus,
}

/// Which providers have a stored key: one DPAPI decrypt for all of them.
/// An unreadable store reports every key as missing (the UI then offers to re-enter).
fn key_status(state: &AppState) -> BTreeMap<String, bool> {
    let present = state.secrets.present_ids().unwrap_or_default();
    ProviderKind::ALL
        .into_iter()
        .filter(|p| p.needs_key())
        .map(|p| (p.id().to_string(), present.contains(p.id())))
        .collect()
}

fn view(app: &AppHandle) -> SettingsView {
    let state = app.state::<AppState>();
    SettingsView {
        settings: state.settings_snapshot(),
        key_status: key_status(&state),
        paused: state.paused.load(Ordering::SeqCst),
        version: app.package_info().version.to_string(),
        hotkeys: state.hotkey_report.guard().clone(),
        health: crate::health::status(app),
    }
}

/// Push fresh state to the Settings window (e.g. after a tray action).
pub fn notify_settings_changed(app: &AppHandle) {
    if app.get_webview_window(SETTINGS).is_some() {
        let _ = app.emit_to(SETTINGS, "settings:changed", view(app));
    }
}

// ---------------------------------------------------------------- toast window

/// The toast window has nothing left to show. `last_id` is the newest toast id it
/// has seen; the window is hidden only if no newer toast was emitted since.
#[tauri::command]
pub fn toast_idle(app: AppHandle, window: WebviewWindow, last_id: u64) -> CmdResult<()> {
    ensure(&window, TOAST)?;
    windows::hide_toast(&app, Some(last_id));
    Ok(())
}

// ---------------------------------------------------------- quick-input window

#[tauri::command]
pub fn quick_input_state(app: AppHandle, window: WebviewWindow) -> CmdResult<QuickInputOpenPayload> {
    ensure(&window, QUICK_INPUT)?;
    Ok(windows::quick_input_payload(&app))
}

#[tauri::command]
pub async fn quick_input_submit(
    app: AppHandle,
    window: WebviewWindow,
    text: String,
    target: Lang,
) -> CmdResult<SubmitResult> {
    ensure(&window, QUICK_INPUT)?;
    let mut text = text;
    // Hard cap before any processing (UI also limits to 500).
    if text.chars().count() > 2000 {
        text.zeroize();
        return Err(OutboundError::new("text_too_long"));
    }
    let result = outbound::submit(&app, &text, target).await;
    text.zeroize();
    result
}

/// Called after the brief "Copied" preview: hide, restore focus, optional auto-paste.
/// A late call from an older session (bar reopened meanwhile) is ignored.
#[tauri::command]
pub fn quick_input_finish(app: AppHandle, window: WebviewWindow, session: u64) -> CmdResult<()> {
    ensure(&window, QUICK_INPUT)?;
    if !windows::is_current_session(&app, session) {
        return Ok(());
    }
    let auto_paste = app.state::<AppState>().settings_snapshot().auto_paste_enabled;
    windows::dismiss_quick_input(&app, true, auto_paste);
    Ok(())
}

#[tauri::command]
pub fn quick_input_cancel(app: AppHandle, window: WebviewWindow, session: u64, draft: String) -> CmdResult<()> {
    ensure(&window, QUICK_INPUT)?;
    if !windows::is_current_session(&app, session) {
        let mut draft = draft;
        draft.zeroize();
        return Ok(());
    }
    {
        let state = app.state::<AppState>();
        let mut qi = state.quick_input.guard();
        qi.draft.zeroize();
        qi.draft = draft.chars().take(500).collect();
    }
    let mut draft = draft;
    draft.zeroize();
    windows::dismiss_quick_input(&app, true, false);
    Ok(())
}

/// Up-arrow recall: unsent draft first, else the last outbound source text (RAM only).
#[tauri::command]
pub fn quick_input_recall(app: AppHandle, window: WebviewWindow) -> CmdResult<Option<String>> {
    ensure(&window, QUICK_INPUT)?;
    let state = app.state::<AppState>();
    let draft = state.quick_input.guard().draft.clone();
    if !draft.trim().is_empty() {
        return Ok(Some(draft));
    }
    Ok(state.history.guard().last_outbound_source().map(str::to_string))
}

#[tauri::command]
pub fn quick_input_set_target(app: AppHandle, window: WebviewWindow, target: Lang) -> CmdResult<()> {
    ensure(&window, QUICK_INPUT)?;
    tray::set_target(&app, target);
    Ok(())
}

// ------------------------------------------------------------- settings window

#[tauri::command]
pub fn get_settings_view(app: AppHandle, window: WebviewWindow) -> CmdResult<SettingsView> {
    ensure(&window, SETTINGS)?;
    Ok(view(&app))
}

/// Save order: validate -> OS side effects (autostart) -> disk -> RAM state.
/// A failed disk write leaves RAM, disk and registry consistent with the old settings.
#[tauri::command]
pub fn save_settings(app: AppHandle, window: WebviewWindow, settings: Settings) -> CmdResult<SettingsView> {
    ensure(&window, SETTINGS)?;
    let state = app.state::<AppState>();
    let old = state.settings_snapshot();
    let mut new = settings.normalized();

    // settings.json must never hold credentials: validate a changed endpoint
    // (https only, no user:pass@, no ?query / #fragment) before it is stored.
    if new.provider_models.openai_endpoint != old.provider_models.openai_endpoint {
        validate_https_endpoint(&new.provider_models.openai_endpoint)
            .map_err(|e| OutboundError { code: e.code().into(), detail: e.detail().map(str::to_string) })?;
    }

    if new.launch_at_startup != old.launch_at_startup {
        let al = app.autolaunch();
        let ok = if new.launch_at_startup { al.enable() } else { al.disable() }.is_ok();
        if !ok {
            // Keep the stored preference in line with the real OS state.
            new.launch_at_startup = old.launch_at_startup;
        }
    }

    state.settings_store.save(&new).map_err(|_| OutboundError::new("save_failed"))?;
    *state.settings.write_safe() = new.clone();

    if new.hotkey_quick_input != old.hotkey_quick_input || new.hotkey_toggle_pause != old.hotkey_toggle_pause {
        hotkeys::apply_and_report(&app, &new);
    }
    let provider_changed =
        new.active_provider != old.active_provider || new.provider_models != old.provider_models;
    if provider_changed {
        state.invalidate_provider();
    }
    // Cached results belong to one provider/model and one native language.
    if provider_changed || new.native_lang != old.native_lang {
        state.cache.guard().clear();
    }
    if new.trigger_mode != old.trigger_mode {
        state.double_copy.guard().reset();
    }
    tray::refresh(&app);
    Ok(view(&app))
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyCheck {
    pub normalized: Option<String>,
    pub error: Option<HotkeyError>,
    pub warning: Option<HotkeyWarning>,
}

#[tauri::command]
pub fn check_hotkey(window: WebviewWindow, hotkey: String) -> CmdResult<HotkeyCheck> {
    ensure(&window, SETTINGS)?;
    Ok(match Hotkey::parse(&hotkey) {
        Ok(h) => HotkeyCheck { normalized: Some(h.to_display()), error: None, warning: h.warning() },
        Err(e) => HotkeyCheck { normalized: None, error: Some(e), warning: None },
    })
}

fn keyed_provider(id: &str) -> CmdResult<ProviderKind> {
    ProviderKind::from_id(id).filter(|p| p.needs_key()).ok_or_else(|| OutboundError::new("invalid_config"))
}

#[tauri::command]
pub fn set_api_key(
    app: AppHandle,
    window: WebviewWindow,
    provider: String,
    key: String,
) -> CmdResult<BTreeMap<String, bool>> {
    ensure(&window, SETTINGS)?;
    let key = Zeroizing::new(key);
    let kind = keyed_provider(&provider)?;
    let state = app.state::<AppState>();
    state.secrets.set(kind.id(), &key).map_err(|e| match e {
        crate::security::secret_store::SecretStoreError::InvalidKey => OutboundError::new("invalid_key"),
        _ => OutboundError::new("secret_store"),
    })?;
    state.invalidate_provider();
    Ok(key_status(&state))
}

#[tauri::command]
pub fn clear_api_key(app: AppHandle, window: WebviewWindow, provider: String) -> CmdResult<BTreeMap<String, bool>> {
    ensure(&window, SETTINGS)?;
    let kind = keyed_provider(&provider)?;
    let state = app.state::<AppState>();
    state.secrets.remove(kind.id()).map_err(|_| OutboundError::new("secret_store"))?;
    state.invalidate_provider();
    Ok(key_status(&state))
}

/// Open the provider's official key page (fixed allow-list in `platform::key_page`).
#[tauri::command]
pub fn open_key_page(window: WebviewWindow, provider: String) -> CmdResult<()> {
    ensure(&window, SETTINGS)?;
    let kind = keyed_provider(&provider)?;
    if crate::platform::key_page::open_key_page(kind.id()) {
        Ok(())
    } else {
        Err(OutboundError::new("open_failed"))
    }
}

/// Translate a fixed sample with the active provider (Settings "Test" button).
#[tauri::command]
pub async fn test_provider(app: AppHandle, window: WebviewWindow) -> CmdResult<String> {
    ensure(&window, SETTINGS)?;
    let state = app.state::<AppState>();
    let s = state.settings_snapshot();
    let provider = state
        .provider()
        .map_err(|e| OutboundError { code: e.code().into(), detail: e.detail().map(str::to_string) })?;
    let (sample, source) = if s.native_lang.is_chinese() {
        ("Hello team, let's push mid together!", Lang::En)
    } else {
        ("大家好，我们一起去中路吧！", Lang::ZhCn)
    };
    let req = TranslationRequest {
        text: sample.into(),
        source_lang: Some(source),
        target_lang: s.native_lang,
        game_tone: true,
        timeout_ms: DEFAULT_TIMEOUT_MS,
    };
    // The explicit test ignores any cooldown, but its outcome still updates health
    // (a successful test clears a stale "key invalid" warning).
    let started = std::time::Instant::now();
    let result = execute(provider.as_ref(), &req).await;
    crate::health::record(&app, result.as_ref().map(|_| started.elapsed()));
    result
        .map(|r| r.translated_text)
        .map_err(|e| OutboundError { code: e.code().into(), detail: e.detail().map(str::to_string) })
}

#[tauri::command]
pub fn preview_toast(app: AppHandle, window: WebviewWindow) -> CmdResult<()> {
    ensure(&window, SETTINGS)?;
    toast::show_preview(&app);
    Ok(())
}

#[tauri::command]
pub fn accept_disclaimer(app: AppHandle, window: WebviewWindow) -> CmdResult<SettingsView> {
    ensure(&window, SETTINGS)?;
    let state = app.state::<AppState>();
    state.settings.write_safe().disclaimer_accepted = true;
    state
        .settings_store
        .save(&state.settings_snapshot())
        .map_err(|_| OutboundError::new("save_failed"))?;
    Ok(view(&app))
}

#[tauri::command]
pub fn set_paused(app: AppHandle, window: WebviewWindow, paused: bool) -> CmdResult<SettingsView> {
    ensure(&window, SETTINGS)?;
    let is_paused = app.state::<AppState>().paused.load(Ordering::SeqCst);
    if is_paused != paused {
        tray::toggle_pause(&app);
    }
    Ok(view(&app))
}

#[tauri::command]
pub fn clear_ram_data(app: AppHandle, window: WebviewWindow) -> CmdResult<()> {
    ensure(&window, SETTINGS)?;
    app.state::<AppState>().clear_ram_data();
    // Also drop text still held by the webviews (visible toasts, the hidden bar).
    toast::clear_all(&app);
    let _ = app.emit_to(QUICK_INPUT, "quick-input:clear", ());
    tray::refresh(&app);
    Ok(())
}
