//! System tray: the app's persistent anchor (status icon, tooltip, quick menu).

use crate::app_state::{AppState, LockExt, RwExt};
use crate::core::lang::Lang;
use crate::core::router::{Direction, target_cycle};
use crate::core::health::{HealthStatus, Level};
use crate::core::settings::{TriggerMode, UiLang};
use crate::i18n::t;
use crate::tray_icon::{self, Dot};
use crate::windows::open_settings;
use std::sync::atomic::Ordering;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

pub const TRAY_ID: &str = "main";
const ICON_SIZE: u32 = 32;

fn icon(dot: Dot) -> Image<'static> {
    Image::new_owned(tray_icon::render(ICON_SIZE, dot), ICON_SIZE, ICON_SIZE)
}

/// Problems win over "paused": a broken key must show even while paused.
fn dot(app: &AppHandle, health: &HealthStatus) -> Dot {
    match health.level {
        Level::Error => Dot::Error,
        Level::Warning => Dot::Warning,
        Level::Ok if app.state::<AppState>().paused.load(Ordering::SeqCst) => Dot::Paused,
        Level::Ok => Dot::Active,
    }
}

/// One-line, user-facing description of a health problem (`health.*` in i18n).
pub fn health_text(ui: UiLang, health: &HealthStatus) -> Option<String> {
    let code = health.code.as_deref()?;
    Some(t(ui, &format!("health.{code}")).replace("{detail}", health.detail.as_deref().unwrap_or("")))
}

fn tooltip(app: &AppHandle, health: &HealthStatus) -> String {
    let state = app.state::<AppState>();
    let s = state.settings_snapshot();
    let paused = state.paused.load(Ordering::SeqCst);
    let status = health_text(s.ui_lang, health)
        .map(|m| format!("⚠ {m}"))
        .unwrap_or_else(|| t(s.ui_lang, if paused { "common.paused" } else { "common.active" }));
    let mut text = format!("{} · {} ↔ {} · {}", t(s.ui_lang, "app.name"), s.native_lang.badge(), s.target_lang.badge(), status);
    // How much of the first connection's daily quota is left.
    if let Some(c) = s.primary_connection() {
        let u = crate::usage::view(app, c);
        if let Some(left) = u.remaining {
            let line = t(s.ui_lang, "tray.leftToday")
                .replace("{left}", &left.to_string())
                .replace("{limit}", &u.limit.to_string());
            text = format!("{text}\n{line}");
        }
    }
    // Windows truncates tray tooltips at 127 characters.
    text.chars().take(127).collect()
}

fn preview(text: &str, max: usize) -> String {
    let one_line: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() > max {
        format!("{}…", one_line.chars().take(max).collect::<String>())
    } else {
        one_line
    }
}

fn build_menu(app: &AppHandle, health: &HealthStatus) -> tauri::Result<Menu<Wry>> {
    let state = app.state::<AppState>();
    let s = state.settings_snapshot();
    let ui = s.ui_lang;
    let paused = state.paused.load(Ordering::SeqCst);

    let targets: Vec<CheckMenuItem<Wry>> = target_cycle(&s.enabled_target_langs, s.native_lang)
        .into_iter()
        .map(|l| {
            CheckMenuItem::with_id(app, format!("target:{}", l.code()), l.badge(), true, l == s.target_lang, None::<&str>)
        })
        .collect::<tauri::Result<_>>()?;
    let target_refs: Vec<&dyn tauri::menu::IsMenuItem<Wry>> =
        targets.iter().map(|i| i as &dyn tauri::menu::IsMenuItem<Wry>).collect();
    let target_menu = Submenu::with_id_and_items(app, "targets", t(ui, "tray.target"), true, &target_refs)?;

    let pause = MenuItem::with_id(
        app,
        "toggle_pause",
        t(ui, if paused { "tray.resume" } else { "tray.pause" }),
        true,
        None::<&str>,
    )?;
    let single = CheckMenuItem::with_id(
        app,
        "toggle_single_copy",
        t(ui, "tray.singleCopy"),
        true,
        s.trigger_mode == TriggerMode::SingleCopy,
        None::<&str>,
    )?;

    let history_items: Vec<MenuItem<Wry>> = {
        let h = state.history.guard();
        h.items()
            .map(|e| {
                let mark = if e.direction == Direction::Outbound { "↑" } else { "↓" };
                let arrow = format!("{mark} {}→{}", e.source_badge, e.target.badge());
                MenuItem::with_id(
                    app,
                    format!("history:{}", e.id),
                    format!("{arrow}  {}", preview(&e.translated_text, 42)),
                    true,
                    None::<&str>,
                )
            })
            .collect::<tauri::Result<_>>()?
    };
    let empty = MenuItem::with_id(app, "history_empty", t(ui, "tray.historyEmpty"), false, None::<&str>)?;
    let history_refs: Vec<&dyn tauri::menu::IsMenuItem<Wry>> = if history_items.is_empty() {
        vec![&empty]
    } else {
        history_items.iter().map(|i| i as &dyn tauri::menu::IsMenuItem<Wry>).collect()
    };
    let history_menu = Submenu::with_id_and_items(app, "history", t(ui, "tray.history"), true, &history_refs)?;

    let settings = MenuItem::with_id(app, "open_settings", t(ui, "tray.settings"), true, None::<&str>)?;
    // A way out of the region picker that never depends on its page.
    let close_region = if crate::region::is_open() {
        Some(MenuItem::with_id(app, "close_region", t(ui, "tray.closeRegion"), true, None::<&str>)?)
    } else {
        None
    };
    let quit = MenuItem::with_id(app, "quit", t(ui, "tray.quit"), true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;

    let mut items: Vec<&dyn tauri::menu::IsMenuItem<Wry>> = Vec::new();
    // A problem is the first thing in the menu; clicking it opens Settings.
    let problem = match health_text(ui, health) {
        Some(msg) => Some((
            MenuItem::with_id(app, "health", format!("⚠ {msg}"), true, None::<&str>)?,
            PredefinedMenuItem::separator(app)?,
        )),
        None => None,
    };
    if let Some((item, sep)) = &problem {
        items.push(item);
        items.push(sep);
    }
    if let Some(item) = &close_region {
        items.push(item);
    }
    items.extend([
        &target_menu as &dyn tauri::menu::IsMenuItem<Wry>,
        &sep1,
        &pause,
        &single,
        &history_menu,
        &sep2,
        &settings,
        &quit,
    ]);
    Menu::with_items(app, &items)
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let health = crate::health::status(app);
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon(dot(app, &health)))
        .tooltip(tooltip(app, &health))
        .menu(&build_menu(app, &health)?)
        .show_menu_on_left_click(false)
        .on_menu_event(handle_menu)
        .on_tray_icon_event(|tray, ev| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                open_settings(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

/// Rebuild menu/icon/tooltip after any state change.
pub fn refresh(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else { return };
    let health = crate::health::status(app);
    if let Ok(menu) = build_menu(app, &health) {
        let _ = tray.set_menu(Some(menu));
    }
    let _ = tray.set_icon(Some(icon(dot(app, &health))));
    let _ = tray.set_tooltip(Some(tooltip(app, &health)));
}

pub fn toggle_pause(app: &AppHandle) {
    let state = app.state::<AppState>();
    let was = state.paused.fetch_xor(true, Ordering::SeqCst);
    if !was {
        state.double_copy.guard().reset();
    }
    refresh(app);
    crate::commands::notify_settings_changed(app);
}

fn persist(app: &AppHandle) {
    let state = app.state::<AppState>();
    let s = state.settings_snapshot();
    if state.settings_store.save(&s).is_err() {
        crate::app_state::log_error("settings_save", "-");
    }
}

pub fn set_target(app: &AppHandle, lang: Lang) {
    let state = app.state::<AppState>();
    {
        let mut s = state.settings.write_safe();
        if lang == s.native_lang {
            return;
        }
        s.target_lang = lang;
        if !s.enabled_target_langs.contains(&lang) {
            s.enabled_target_langs.push(lang);
        }
        *s = s.clone().normalized();
    }
    persist(app);
    refresh(app);
    crate::commands::notify_settings_changed(app);
}

fn handle_menu(app: &AppHandle, ev: MenuEvent) {
    let id = ev.id().as_ref().to_string();
    let state = app.state::<AppState>();
    match id.as_str() {
        "toggle_pause" => toggle_pause(app),
        "toggle_single_copy" => {
            {
                let mut s = state.settings.write_safe();
                s.trigger_mode = match s.trigger_mode {
                    TriggerMode::DoubleCopy => TriggerMode::SingleCopy,
                    TriggerMode::SingleCopy => TriggerMode::DoubleCopy,
                };
            }
            state.double_copy.guard().reset();
            persist(app);
            refresh(app);
            crate::commands::notify_settings_changed(app);
        }
        "open_settings" | "health" => open_settings(app),
        "close_region" => crate::region::request_close(app),
        "quit" => app.exit(0),
        other => {
            if let Some(code) = other.strip_prefix("target:") {
                if let Some(l) = Lang::from_code(code) {
                    set_target(app, l);
                }
            } else if let Some(hid) = other.strip_prefix("history:").and_then(|s| s.parse::<u64>().ok()) {
                let text = state.history.guard().get(hid).map(|e| e.translated_text.clone());
                if let Some(text) = text {
                    let _ = crate::outbound::copy_with_guard(app, &text);
                }
            }
        }
    }
}
