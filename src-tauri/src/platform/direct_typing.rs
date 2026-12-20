//! Direct typing (opt-in, OFF by default): runs the typing helper
//! (`crates/win-input`) as a separate process, started from this same exe
//! with `--direct-typing`. See CLAUDE.md rule 7.
//!
//! This process never installs a keyboard hook. Only the helper does, and only
//! while the user is typing a sentence. The helper quits when this app exits,
//! even after a crash (it watches our process id). If it stops on its own, the
//! user is told why (toast + Settings).

use serde::Serialize;
use std::process::{Child, Command};
use std::sync::Mutex;
use std::time::Duration;
use tauri::AppHandle;

#[derive(Debug, Clone, Serialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct DirectTypingStatus {
    pub running: bool,
    /// Why the helper is not running although the setting is on (an error code).
    pub error: Option<String>,
}

struct Helper {
    child: Option<Child>,
    /// Bumped on every start/stop, so an old watcher thread stops quietly.
    generation: u64,
    error: Option<String>,
    /// The running helper reads keys as VNI.
    vni: bool,
}

static HELPER: Mutex<Helper> = Mutex::new(Helper { child: None, generation: 0, error: None, vni: false });

fn lock() -> std::sync::MutexGuard<'static, Helper> {
    HELPER.lock().unwrap_or_else(|e| e.into_inner())
}

/// Error code for a helper that exited with `code`.
fn exit_reason(code: Option<i32>) -> &'static str {
    match code {
        Some(0) => "direct_typing_quit",
        Some(2) => "direct_typing_already_running",
        Some(4) => "direct_typing_hotkey_taken",
        Some(5) => "direct_typing_watchdog",
        _ => "direct_typing_stopped",
    }
}

/// Start or stop the helper to match the settings. A change of typing method
/// restarts it (the method is fixed for the life of the helper).
pub fn sync(app: &AppHandle, enabled: bool, vni: bool) {
    if !enabled {
        stop();
        return;
    }
    let same = {
        let h = lock();
        h.child.is_some() && h.vni == vni
    };
    if !same {
        stop();
        start(app, vni);
    }
}

pub fn status() -> DirectTypingStatus {
    let h = lock();
    DirectTypingStatus { running: h.child.is_some(), error: h.error.clone() }
}

fn start(app: &AppHandle, vni: bool) {
    let mut h = lock();
    if h.child.is_some() {
        return;
    }
    h.generation += 1;
    h.error = None;
    h.vni = vni;
    let pipe = super::refine_link::pipe_name();
    let spawned = std::env::current_exe().and_then(|exe| {
        let mut cmd = Command::new(exe);
        cmd.args([win_input::HELPER_FLAG, win_input::PARENT_FLAG, &std::process::id().to_string()]);
        cmd.args([win_input::PIPE_FLAG, &pipe]);
        if vni {
            cmd.arg(win_input::VNI_FLAG);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        cmd.spawn()
    });
    match spawned {
        Ok(child) => {
            // AI tier: answer the helper's questions over its pipe.
            let (link_app, pid) = (app.clone(), child.id());
            std::thread::spawn(move || super::refine_link::serve(link_app, pipe, pid));
            h.child = Some(child);
            let generation = h.generation;
            let app = app.clone();
            std::thread::spawn(move || watch(app, generation));
        }
        Err(_) => {
            crate::app_state::log_error("direct_typing_start_failed", "-");
            h.error = Some("direct_typing_start_failed".into());
        }
    }
}

/// Stop the helper (setting turned off, or the app is quitting).
pub fn stop() {
    let mut h = lock();
    h.generation += 1;
    h.error = None;
    if let Some(mut child) = h.child.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Poll the helper once a second; when it exits on its own, record why and
/// tell the user.
fn watch(app: AppHandle, generation: u64) {
    loop {
        std::thread::sleep(Duration::from_secs(1));
        let reason = {
            let mut h = lock();
            if h.generation != generation {
                return;
            }
            let Some(child) = h.child.as_mut() else { return };
            match child.try_wait() {
                Ok(None) => continue,
                Ok(Some(st)) => exit_reason(st.code()),
                Err(_) => "direct_typing_stopped",
            }
        };
        {
            let mut h = lock();
            h.child = None;
            h.error = Some(reason.into());
        }
        crate::app_state::log_error(reason, "-");
        let s = {
            use tauri::Manager;
            app.state::<crate::app_state::AppState>().settings_snapshot()
        };
        crate::toast::show_error(&app, s.native_lang.badge(), s.target_lang.badge(), reason, None, "");
        crate::commands::notify_settings_changed(&app);
        return;
    }
}

#[cfg(test)]
mod tests {
    use super::exit_reason;

    #[test]
    fn exit_codes_map_to_reasons() {
        assert_eq!(exit_reason(Some(0)), "direct_typing_quit");
        assert_eq!(exit_reason(Some(2)), "direct_typing_already_running");
        assert_eq!(exit_reason(Some(4)), "direct_typing_hotkey_taken");
        assert_eq!(exit_reason(Some(5)), "direct_typing_watchdog");
        assert_eq!(exit_reason(Some(3)), "direct_typing_stopped");
        assert_eq!(exit_reason(None), "direct_typing_stopped");
    }
}
