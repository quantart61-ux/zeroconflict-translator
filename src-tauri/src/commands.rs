//! Thin IPC layer. Every command validates its caller window (defense in depth on
//! top of Capabilities) and its inputs, then delegates to the modules above.

use crate::app_state::{AppState, LockExt, RwExt};
use crate::core::hotkey::{Hotkey, HotkeyError, HotkeyWarning};
use crate::core::lang::Lang;
use crate::core::fast_tier::{self, FastView};
use crate::core::health::HealthStatus;
use crate::core::router::target_cycle;
use crate::platform::direct_typing::{self, DirectTypingStatus};
use crate::core::settings::{Connection, ProviderKind, Settings};
use crate::hotkeys::{self, HotkeyReport};
use crate::outbound::{self, OutboundError, SubmitResult};
use crate::providers::http::validate_endpoint;
use crate::providers::{DEFAULT_TIMEOUT_MS, TranslationError, TranslationRequest};
use crate::usage::UsageView;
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

/// Live state of one API connection, next to its settings.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionState {
    pub has_key: bool,
    /// The connection works without a key (local gateway).
    pub key_optional: bool,
    pub health: HealthStatus,
    pub usage: UsageView,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    pub settings: Settings,
    /// By connection id.
    pub connections: BTreeMap<String, ConnectionState>,
    pub paused: bool,
    pub version: String,
    pub hotkeys: HotkeyReport,
    pub health: HealthStatus,
    pub direct_typing: DirectTypingStatus,
}

/// One DPAPI decrypt for all connections. An unreadable store reports every key
/// as missing (the UI then offers to re-enter).
fn connection_states(app: &AppHandle, s: &Settings) -> BTreeMap<String, ConnectionState> {
    let present = app.state::<AppState>().secrets.present_ids().unwrap_or_default();
    s.connections
        .iter()
        .map(|c| {
            let has_key = present.contains(&c.id);
            let missing = c.needs_key() && !has_key;
            let st = ConnectionState {
                has_key,
                key_optional: !c.needs_key(),
                health: crate::health::connection_status(app, c, missing),
                usage: crate::usage::view(app, c),
            };
            (c.id.clone(), st)
        })
        .collect()
}

fn view(app: &AppHandle) -> SettingsView {
    let state = app.state::<AppState>();
    let settings = state.settings_snapshot();
    SettingsView {
        connections: connection_states(app, &settings),
        settings,
        paused: state.paused.load(Ordering::SeqCst),
        version: app.package_info().version.to_string(),
        hotkeys: state.hotkey_report.guard().clone(),
        health: crate::health::status(app),
        direct_typing: crate::platform::direct_typing::status(),
    }
}

fn to_cmd_error(e: &TranslationError) -> OutboundError {
    OutboundError { code: e.code().into(), detail: crate::translate::user_detail(e) }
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

/// Where the popup's cards are (CSS px) and whether one is pinned. Used only to
/// know when the cursor is over a card and how big the card that follows it is.
#[tauri::command]
pub fn toast_layout(app: AppHandle, window: WebviewWindow, cards: Vec<crate::toast_track::CardBox>, pinned: bool) -> CmdResult<()> {
    ensure(&window, TOAST)?;
    crate::toast_track::on_layout(&app, cards, pinned);
    Ok(())
}

// ---------------------------------------------------------- region picker window

/// The user drew a box around the text to read (CSS px of the picker window).
#[tauri::command]
pub fn region_pick(app: AppHandle, window: WebviewWindow, x: f64, y: f64, w: f64, h: f64) -> CmdResult<()> {
    ensure(&window, crate::region::REGION)?;
    crate::region::on_picked(&app, &window, x, y, w, h).map_err(OutboundError::new)
}

#[tauri::command]
pub fn region_cancel(app: AppHandle, window: WebviewWindow) -> CmdResult<()> {
    ensure(&window, crate::region::REGION)?;
    crate::region::on_cancel(&app);
    Ok(())
}

/// The picker page loaded: what to draw, if a picker is open (the open event
/// may have been sent before the page listened).
#[tauri::command]
pub fn region_state(window: WebviewWindow) -> CmdResult<Option<crate::region::PickerOpen>> {
    ensure(&window, crate::region::REGION)?;
    Ok(crate::region::pending())
}

/// The picker page has drawn: show it.
#[tauri::command]
pub fn region_ready(app: AppHandle, window: WebviewWindow, session: u64) -> CmdResult<()> {
    ensure(&window, crate::region::REGION)?;
    crate::region::on_ready(&app, session);
    Ok(())
}

/// Settings: open the region picker.
#[tauri::command]
pub fn open_region_picker(app: AppHandle, window: WebviewWindow) -> CmdResult<()> {
    ensure(&window, SETTINGS)?;
    crate::region::open_picker(&app);
    Ok(())
}

/// Settings: OCR languages installed in Windows.
#[tauri::command]
pub fn ocr_languages(window: WebviewWindow) -> CmdResult<Vec<crate::core::lang::Lang>> {
    ensure(&window, SETTINGS)?;
    Ok(crate::region::installed_langs())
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
    pasted: bool,
    force_ai: bool,
) -> CmdResult<SubmitResult> {
    ensure(&window, QUICK_INPUT)?;
    let mut text = text;
    // Hard cap before any processing (UI also limits to 500).
    if text.chars().count() > 2000 {
        text.zeroize();
        return Err(OutboundError::new("text_too_long"));
    }
    let result = outbound::submit(&app, &text, target, pasted, force_ai).await;
    text.zeroize();
    result
}

/// AI sentence for what is typed so far, after a pause (see `outbound::refine`).
/// The bar only shows it; Enter still goes through `quick_input_submit`, which
/// finds the same sentence in the RAM cache.
#[tauri::command]
pub async fn quick_input_refine(app: AppHandle, window: WebviewWindow, text: String, target: Lang) -> CmdResult<String> {
    ensure(&window, QUICK_INPUT)?;
    let text = Zeroizing::new(text);
    if text.chars().count() > 2000 {
        return Err(OutboundError::new("text_too_long"));
    }
    let s = app.state::<AppState>().settings_snapshot();
    if !target_cycle(&s.enabled_target_langs, s.native_lang).contains(&target) {
        return Err(OutboundError::new("invalid_target"));
    }
    outbound::refine(&app, &text, s.native_lang, target).await
}

/// Instant offline translation of what is typed so far (no network, no state).
/// None when the fast tier is off or does not cover this language pair.
#[tauri::command]
pub fn quick_input_fast(app: AppHandle, window: WebviewWindow, text: String, target: Lang) -> CmdResult<Option<FastView>> {
    ensure(&window, QUICK_INPUT)?;
    let mut text = Zeroizing::new(text);
    let state = app.state::<AppState>();
    let s = state.settings_snapshot();
    let game = state.quick_input.guard().game;
    let view = fast_tier::view(&text, s.native_lang, target, s.fast_translate, game);
    text.zeroize();
    Ok(view)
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

    // settings.json must never hold credentials: every endpoint must be https (or
    // http to this PC), without user:pass@, ?query or #fragment, before it is stored.
    for c in new.connections.iter().filter(|c| c.kind == ProviderKind::OpenaiCompatible) {
        validate_endpoint(&c.endpoint).map_err(|e| to_cmd_error(&e))?;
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

    if new.hotkey_quick_input != old.hotkey_quick_input
        || new.hotkey_toggle_pause != old.hotkey_toggle_pause
        || new.hotkey_pin_toast != old.hotkey_pin_toast
        || new.hotkey_region != old.hotkey_region
        || new.hotkey_region_pick != old.hotkey_region_pick
    {
        hotkeys::apply_and_report(&app, &new);
    }
    // A connection whose provider, model or endpoint changed starts fresh; a removed
    // one also loses its stored key and its usage count.
    let same_target = |a: &Connection, b: &Connection| a.kind == b.kind && a.model == b.model && a.endpoint == b.endpoint;
    let mut provider_changed = false;
    for o in &old.connections {
        match new.connection(&o.id) {
            Some(n) if same_target(o, n) => {}
            Some(n) => {
                // A key for one service is useless (and should not be sent) to another.
                if n.kind != o.kind {
                    let _ = state.secrets.remove(&o.id);
                    crate::usage::reset(&app, &o.id);
                }
                state.invalidate_connection(&o.id);
                provider_changed = true;
            }
            None => {
                state.invalidate_connection(&o.id);
                let _ = state.secrets.remove(&o.id);
                crate::usage::reset(&app, &o.id);
                provider_changed = true;
            }
        }
    }
    // Cached results belong to one provider/model, one native language and one game.
    if provider_changed || new.native_lang != old.native_lang || new.game_name != old.game_name {
        state.cache.guard().clear();
    }
    if new.direct_typing_active() != old.direct_typing_active() || new.typing_method != old.typing_method {
        direct_typing::sync(&app, new.direct_typing_active(), new.typing_method == crate::core::settings::TypingMethod::Vni);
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

/// A saved connection that can hold a key (anything but the offline demo).
fn keyed_connection(app: &AppHandle, id: &str) -> CmdResult<Connection> {
    app.state::<AppState>()
        .settings_snapshot()
        .connection(id)
        .filter(|c| c.kind.needs_key())
        .cloned()
        .ok_or_else(|| OutboundError::new("invalid_config"))
}

#[tauri::command]
pub fn set_api_key(app: AppHandle, window: WebviewWindow, connection: String, key: String) -> CmdResult<SettingsView> {
    ensure(&window, SETTINGS)?;
    let key = Zeroizing::new(key);
    let conn = keyed_connection(&app, &connection)?;
    let state = app.state::<AppState>();
    state.secrets.set(&conn.id, &key).map_err(|e| match e {
        crate::security::secret_store::SecretStoreError::InvalidKey => OutboundError::new("invalid_key"),
        _ => OutboundError::new("secret_store"),
    })?;
    state.invalidate_connection(&conn.id);
    // A new key comes with its own, untouched daily quota.
    crate::usage::reset(&app, &conn.id);
    tray::refresh(&app);
    Ok(view(&app))
}

#[tauri::command]
pub fn clear_api_key(app: AppHandle, window: WebviewWindow, connection: String) -> CmdResult<SettingsView> {
    ensure(&window, SETTINGS)?;
    let conn = keyed_connection(&app, &connection)?;
    let state = app.state::<AppState>();
    state.secrets.remove(&conn.id).map_err(|_| OutboundError::new("secret_store"))?;
    state.invalidate_connection(&conn.id);
    tray::refresh(&app);
    Ok(view(&app))
}

/// Open the provider's official key page (fixed allow-list in `platform::key_page`).
#[tauri::command]
pub fn open_key_page(window: WebviewWindow, provider: String) -> CmdResult<()> {
    ensure(&window, SETTINGS)?;
    let kind = ProviderKind::from_id(&provider).ok_or_else(|| OutboundError::new("invalid_config"))?;
    if crate::platform::key_page::open_key_page(kind.id()) {
        Ok(())
    } else {
        Err(OutboundError::new("open_failed"))
    }
}

/// An AI connection slower than this per short line feels slow in chat
/// (Gemini Flash-Lite answers in 0.35-0.7 s; a reasoning model or a busy
/// gateway takes several seconds): the test then suggests a faster model.
pub const SLOW_CHAT_MS: u64 = 1500;

/// Result of the "Test" button: the sample translation and how long it took.
#[derive(Debug, Serialize)]
pub struct TestResult {
    pub text: String,
    pub ms: u64,
    /// An AI connection over `SLOW_CHAT_MS`: show the "pick a fast model" tip.
    pub slow: bool,
}

/// Translate a fixed sample with one connection (its "Test" button).
#[tauri::command]
pub async fn test_provider(app: AppHandle, window: WebviewWindow, connection: String) -> CmdResult<TestResult> {
    ensure(&window, SETTINGS)?;
    let state = app.state::<AppState>();
    let s = state.settings_snapshot();
    let conn = s.connection(&connection).cloned().ok_or_else(|| OutboundError::new("invalid_config"))?;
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
        game: String::new(),
        glossary: Vec::new(),
        timeout_ms: DEFAULT_TIMEOUT_MS,
    };
    // The explicit test ignores any cooldown, but its outcome still updates health
    // (a successful test clears a stale "key invalid" warning).
    let started = std::time::Instant::now();
    let result = crate::translate::attempt(&app, &conn, &req).await;
    let ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    notify_settings_changed(&app);
    let llm = !conn.kind.is_machine() && conn.kind != ProviderKind::Mock;
    result.map(|r| TestResult { text: r.translated_text, ms, slow: llm && ms > SLOW_CHAT_MS }).map_err(|e| to_cmd_error(&e))
}

/// Copy a support report (codes and settings only, see `diagnostics`) and return
/// it for display. Registered with the anti-loop guard, so it is not translated.
#[tauri::command]
pub fn copy_diagnostics(app: AppHandle, window: WebviewWindow) -> CmdResult<String> {
    ensure(&window, SETTINGS)?;
    let text = crate::diagnostics::report(&app);
    outbound::copy_with_guard(&app, &text)?;
    Ok(text)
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
