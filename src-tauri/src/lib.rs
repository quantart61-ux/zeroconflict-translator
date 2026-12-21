//! App bootstrap: plugins (single instance first), state, overlays, tray,
//! hotkeys and the clipboard input source.

pub mod app_state;
pub mod commands;
pub mod core;
pub mod diagnostics;
pub mod health;
pub mod hotkeys;
pub mod i18n;
pub mod inbound;
pub mod outbound;
pub mod platform;
pub mod providers;
pub mod region;
pub mod security;
pub mod storage;
pub mod toast;
pub mod toast_track;
pub mod translate;
pub mod tray;
pub mod tray_icon;
pub mod usage;
pub mod windows;

#[cfg(test)]
mod property_tests;

#[cfg(test)]
mod policy_tests;

use crate::app_state::{AppState, LockExt};
use crate::core::input_source::InputSource;
use crate::platform::clipboard::ClipboardInputSource;
use crate::security::secret_store::SecretStore;
use crate::storage::{APP_DIR_NAME, SettingsStore};
use std::sync::Mutex;
use tauri::{Manager, RunEvent};

const AUTOSTART_ARG: &str = "--autostart";

/// Keeps the clipboard listener alive for the app's lifetime.
struct ClipboardSourceHolder(Mutex<Option<ClipboardInputSource>>);

/// Debug builds only: an end-to-end test instance keeps its settings in a
/// temporary folder, so it never reads or writes the user's own. Release
/// builds always use %AppData%.
#[cfg(debug_assertions)]
fn e2e_config_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("ZC_E2E_CONFIG_DIR").map(std::path::PathBuf::from)
}
#[cfg(not(debug_assertions))]
fn e2e_config_dir() -> Option<std::path::PathBuf> {
    None
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle().clone();
    core::fast_tier::warm();

    // %AppData%\ZeroConflictTranslator\{settings.json, secrets.bin}
    let dir = match e2e_config_dir() {
        Some(d) => d,
        None => app.path().config_dir()?.join(APP_DIR_NAME),
    };
    let store = SettingsStore::new(dir.clone());
    // First run: interface and "your language" follow Windows (not saved
    // until the user changes a setting, so it is re-read until then).
    let settings = if store.exists() {
        store.load()
    } else {
        core::settings::Settings::default().first_run(platform::locale::windows_lang())
    };
    let http = providers::http::build_client().map_err(|_| "http client init failed")?;
    app.manage(AppState::new(settings.clone(), store, SecretStore::new(&dir), http));

    windows::create_overlays(&handle)?;
    tray::create(&handle)?;

    // A shortcut taken by another app is flagged in the tray and opens Settings below.
    let hotkey_conflict = hotkeys::apply_and_report(&handle, &settings);
    hotkeys::start_conflict_retry(&handle);
    toast_track::start(&handle);
    if settings.direct_typing_active() {
        platform::direct_typing::sync(&handle, true, settings.typing_method == core::settings::TypingMethod::Vni);
    }

    // Keep the OS autostart entry in sync with the stored preference.
    {
        use tauri_plugin_autostart::ManagerExt;
        let al = handle.autolaunch();
        let enabled = al.is_enabled().unwrap_or(false);
        if settings.launch_at_startup != enabled {
            let _ = if settings.launch_at_startup { al.enable() } else { al.disable() };
        }
    }

    let paused = app.state::<AppState>().paused.clone();
    let mut source = ClipboardInputSource::new(paused);
    let sink_app = handle.clone();
    // A clipboard listener that cannot start (another app blocking it) must not kill
    // the whole app: the Quick-Input bar still works without it.
    if source.start(Box::new(move |ev| inbound::on_input(&sink_app, ev))).is_ok() {
        app.manage(ClipboardSourceHolder(Mutex::new(Some(source))));
    } else {
        crate::app_state::log_error("clipboard_unavailable", "-");
        health::set_issue(&handle, "clipboard_unavailable", true);
        app.manage(ClipboardSourceHolder(Mutex::new(None)));
    }

    // Only the Windows login autostart starts silently in the tray, and only once the
    // app is ready to translate. A manual launch (Start menu, desktop icon) always shows
    // Settings, otherwise users see nothing happen and think the app is broken.
    let ready = {
        let state = app.state::<AppState>();
        settings.disclaimer_accepted && settings.active_connections().any(|c| state.has_key(c))
    };
    if !(ready && !hotkey_conflict && launched_by_autostart()) {
        windows::open_settings(&handle);
    }
    Ok(())
}

/// The autostart entry is registered with `--autostart` (see the plugin init below).
fn launched_by_autostart() -> bool {
    std::env::args().skip(1).any(|a| a == AUTOSTART_ARG)
}

pub fn run() {
    let app = tauri::Builder::default()
        // Must be first: a second launch just focuses Settings in the running instance.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            windows::open_settings(app);
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(hotkeys::on_shortcut)
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![AUTOSTART_ARG]),
        ))
        .setup(setup)
        .invoke_handler(tauri::generate_handler![
            commands::toast_idle,
            commands::toast_layout,
            commands::region_pick,
            commands::region_cancel,
            commands::region_state,
            commands::region_ready,
            commands::open_region_picker,
            commands::ocr_languages,
            commands::quick_input_state,
            commands::quick_input_submit,
            commands::quick_input_fast,
            commands::quick_input_refine,
            commands::quick_input_finish,
            commands::quick_input_cancel,
            commands::quick_input_recall,
            commands::quick_input_set_target,
            commands::get_settings_view,
            commands::save_settings,
            commands::check_hotkey,
            commands::set_api_key,
            commands::clear_api_key,
            commands::test_provider,
            commands::preview_toast,
            commands::accept_disclaimer,
            commands::set_paused,
            commands::clear_ram_data,
            commands::open_key_page,
            commands::copy_diagnostics,
        ])
        .build(tauri::generate_context!());
    let app = match app {
        Ok(app) => app,
        Err(e) => {
            // Only the error kind, never paths or user data.
            let kind = format!("{e:?}").split(['(', ' ', '{']).next().unwrap_or("unknown").to_string();
            platform::dialog::startup_failed(&kind);
            std::process::exit(1);
        }
    };

    app.run(|app, event| match event {
        // Closing Settings must not quit: the tray is the app's anchor.
        RunEvent::ExitRequested { api, code, .. } if code.is_none() => api.prevent_exit(),
        RunEvent::Exit => {
            platform::direct_typing::stop();
            if let Some(holder) = app.try_state::<ClipboardSourceHolder>()
                && let Some(mut s) = holder.0.guard().take()
            {
                s.stop();
            }
            // Wipe RAM-only chat data (zeroized on drop).
            if let Some(state) = app.try_state::<AppState>() {
                state.clear_ram_data();
            }
        }
        _ => {}
    });
}

#[cfg(test)]
mod config_tests {
    use std::path::Path;

    /// A capability file not listed in tauri.conf.json is silently ignored:
    /// that window can then call nothing, not even listen to events. This is
    /// how the region picker shipped unable to open or close (2026-12-21).
    #[test]
    fn every_capability_file_is_enabled() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let conf: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join("tauri.conf.json")).unwrap()).unwrap();
        let enabled: Vec<&str> = conf["app"]["security"]["capabilities"]
            .as_array()
            .expect("capabilities list")
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        for entry in std::fs::read_dir(dir.join("capabilities")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let cap: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let id = cap["identifier"].as_str().expect("identifier");
            assert!(enabled.contains(&id), "capability {id} ({}) is not enabled in tauri.conf.json", path.display());
        }
    }
}
