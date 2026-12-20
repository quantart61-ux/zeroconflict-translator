//! Global hotkey registration (RegisterHotKey via the official plugin; no keyboard hooks).

use crate::app_state::{AppState, HotkeyAction, LockExt};
use crate::core::hotkey::Hotkey;
use crate::core::settings::Settings;
use serde::Serialize;
use std::time::Duration;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState};

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyReport {
    /// `None` = registered fine; otherwise `invalid` | `in_use`.
    pub quick_input: Option<String>,
    pub toggle_pause: Option<String>,
    pub pin_toast: Option<String>,
    pub region: Option<String>,
    pub region_pick: Option<String>,
}

impl HotkeyReport {
    fn any(&self) -> bool {
        self.slots().iter().any(|r| r.is_some())
    }
    fn any_in_use(&self) -> bool {
        self.slots().iter().any(|r| r.as_deref() == Some("in_use"))
    }
    fn slots(&self) -> [&Option<String>; 5] {
        [&self.quick_input, &self.toggle_pause, &self.pin_toast, &self.region, &self.region_pick]
    }
}

pub fn on_shortcut(app: &AppHandle, shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() != ShortcutState::Pressed {
        return;
    }
    let action = app.state::<AppState>().hotkeys.guard().get(&shortcut.id()).copied();
    match action {
        Some(HotkeyAction::QuickInput) => crate::windows::toggle_quick_input(app),
        Some(HotkeyAction::TogglePause) => crate::tray::toggle_pause(app),
        Some(HotkeyAction::PinToast) => crate::toast_track::toggle_pin(app),
        Some(HotkeyAction::Region) => crate::region::translate(app),
        Some(HotkeyAction::RegionPick) => crate::region::open_picker(app),
        Some(HotkeyAction::RegionClose) => crate::region::request_close(app),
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

/// Register, store the report and flag a conflict in health (tray + Settings),
/// so a shortcut taken by another app never fails silently. Returns true on conflict.
pub fn apply_and_report(app: &AppHandle, s: &Settings) -> bool {
    let report = apply(app, s);
    let conflict = report.any();
    *app.state::<AppState>().hotkey_report.guard() = report;
    crate::health::set_issue(app, "hotkey_in_use", conflict);
    conflict
}

/// How often a shortcut held by another app is tried again.
const RETRY_EVERY: Duration = Duration::from_secs(15);

/// While a shortcut is taken by another app, keep trying to get it back, so it
/// works again as soon as that app lets go (no restart, no settings change).
pub fn start_conflict_retry(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(RETRY_EVERY);
            let pending = {
                let state = app.state::<AppState>();
                state.hotkey_report.guard().any_in_use()
            };
            if pending {
                // The shortcut manager's window lives on the main thread.
                let a = app.clone();
                let _ = app.run_on_main_thread(move || retry_conflicts(&a));
            }
        }
    });
}

/// Try again only the shortcuts that were taken; never touch working ones.
fn retry_conflicts(app: &AppHandle) {
    let state = app.state::<AppState>();
    let s = state.settings_snapshot();
    let mut report = state.hotkey_report.guard().clone();
    let before = report.clone();
    if report.quick_input.as_deref() == Some("in_use") {
        report.quick_input = register_one(app, &s.hotkey_quick_input, HotkeyAction::QuickInput);
    }
    if report.toggle_pause.as_deref() == Some("in_use") {
        report.toggle_pause = register_one(app, &s.hotkey_toggle_pause, HotkeyAction::TogglePause);
    }
    if report.pin_toast.as_deref() == Some("in_use") {
        report.pin_toast = register_one(app, &s.hotkey_pin_toast, HotkeyAction::PinToast);
    }
    if report.region.as_deref() == Some("in_use") {
        report.region = register_one(app, &s.hotkey_region, HotkeyAction::Region);
    }
    if report.region_pick.as_deref() == Some("in_use") {
        report.region_pick = register_one(app, &s.hotkey_region_pick, HotkeyAction::RegionPick);
    }
    if report == before {
        return;
    }
    let conflict = report.any();
    *state.hotkey_report.guard() = report;
    crate::health::set_issue(app, "hotkey_in_use", conflict);
    crate::commands::notify_settings_changed(app);
}

/// (Re)register every configured hotkey.
pub fn apply(app: &AppHandle, s: &Settings) -> HotkeyReport {
    let _ = app.global_shortcut().unregister_all();
    app.state::<AppState>().hotkeys.guard().clear();
    HotkeyReport {
        quick_input: register_one(app, &s.hotkey_quick_input, HotkeyAction::QuickInput),
        toggle_pause: register_one(app, &s.hotkey_toggle_pause, HotkeyAction::TogglePause),
        pin_toast: register_one(app, &s.hotkey_pin_toast, HotkeyAction::PinToast),
        region: register_one(app, &s.hotkey_region, HotkeyAction::Region),
        region_pick: register_one(app, &s.hotkey_region_pick, HotkeyAction::RegionPick),
    }
}
