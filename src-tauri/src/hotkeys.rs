//! Global hotkey registration (RegisterHotKey via the official plugin; no keyboard hooks).

use crate::app_state::{AppState, HotkeyAction, LockExt};
use crate::core::hotkey::Hotkey;
use crate::core::settings::Settings;
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState};

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyReport {
    /// `None` = registered fine; otherwise `invalid` | `in_use`.
    pub quick_input: Option<String>,
    pub toggle_pause: Option<String>,
}

pub fn on_shortcut(app: &AppHandle, shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() != ShortcutState::Pressed {
        return;
    }
    let action = app.state::<AppState>().hotkeys.guard().get(&shortcut.id()).copied();
    match action {
        Some(HotkeyAction::QuickInput) => crate::windows::toggle_quick_input(app),
        Some(HotkeyAction::TogglePause) => crate::tray::toggle_pause(app),
        None => {}
    }
}

fn register_one(app: &AppHandle, raw: &str, action: HotkeyAction) -> Option<String> {
    if raw.trim().is_empty() {
        return None;
    }
    let Ok(hk) = Hotkey::parse(raw) else { return Some("invalid".into()) };
    let Ok(sc) = hk.to_accelerator().parse::<Shortcut>() else { return Some("invalid".into()) };
    match app.global_shortcut().register(sc) {
        Ok(()) => {
            app.state::<AppState>().hotkeys.guard().insert(sc.id(), action);
            None
        }
        Err(_) => Some("in_use".into()),
    }
}

/// (Re)register every configured hotkey.
pub fn apply(app: &AppHandle, s: &Settings) -> HotkeyReport {
    let _ = app.global_shortcut().unregister_all();
    app.state::<AppState>().hotkeys.guard().clear();
    HotkeyReport {
        quick_input: register_one(app, &s.hotkey_quick_input, HotkeyAction::QuickInput),
        toggle_pause: register_one(app, &s.hotkey_toggle_pause, HotkeyAction::TogglePause),
    }
}
