//! System tray: the app's persistent anchor (status icon, tooltip, quick menu).

use crate::app_state::{AppState, LockExt, RwExt};
use crate::core::lang::Lang;
use crate::core::router::{Direction, target_cycle};
use crate::core::settings::TriggerMode;
use crate::i18n::t;
use crate::tray_icon;
use crate::windows::open_settings;
use std::sync::atomic::Ordering;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

pub const TRAY_ID: &str = "main";
const ICON_SIZE: u32 = 32;

fn icon(active: bool) -> Image<'static> {
    Image::new_owned(tray_icon::render(ICON_SIZE, active), ICON_SIZE, ICON_SIZE)
}

fn tooltip(app: &AppHandle) -> String {
    let state = app.state::<AppState>();
    let s = state.settings_snapshot();
    let paused = state.paused.load(Ordering::SeqCst);
    let status = t(s.ui_lang, if paused { "common.paused" } else { "common.active" });
    format!("{} · {} ↔ {} · {}", t(s.ui_lang, "app.name"), s.native_lang.badge(), s.target_lang.badge(), status)
}

fn preview(text: &str, max: usize) -> String {
    let one_line: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() > max {
        format!("{}…", one_line.chars().take(max).collect::<String>())
    } else {
        one_line
    }
}

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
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
    let quit = MenuItem::with_id(app, "quit", t(ui, "tray.quit"), true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;

    Menu::with_items(
        app,
        &[&target_menu, &sep1, &pause, &single, &history_menu, &sep2, &settings, &quit],
    )
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let active = !app.state::<AppState>().paused.load(Ordering::SeqCst);
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon(active))
        .tooltip(tooltip(app))
        .menu(&build_menu(app)?)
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
    let active = !app.state::<AppState>().paused.load(Ordering::SeqCst);
    if let Ok(menu) = build_menu(app) {
        let _ = tray.set_menu(Some(menu));
    }
    let _ = tray.set_icon(Some(icon(active)));
    let _ = tray.set_tooltip(Some(tooltip(app)));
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
        "open_settings" => open_settings(app),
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
