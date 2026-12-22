//! AI tier for direct typing, app side (design D4, CLAUDE.md rule 7).
//!
//! The helper holds no API key and never calls the network. It sends the
//! Vietnamese sentence it shows over a local pipe; this side translates it
//! with the user's own connections (`outbound::refine`: same filters, cache,
//! 5 s timeout and failover as the bar) and answers with the AI sentence or
//! the reason there is none.
//!
//! Who is on the other end is checked: the pipe's server must be the helper
//! process this app just started (by process id). The text lives in RAM only
//! and is never logged.

use crate::core::lang::Lang;
use ime_core::wire::{self, MAX_LINE, Reply, Request};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::io::AsRawHandle;
use std::time::{Duration, Instant};
use tauri::AppHandle;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;
use zeroize::Zeroize;

/// How long to wait for the helper to create its pipe.
const CONNECT_FOR: Duration = Duration::from_secs(10);

/// A fresh pipe name for one helper run. Not secret (the helper refuses a
/// second instance and checks our process id; we check its), only unlikely
/// to collide.
pub fn pipe_name() -> String {
    use std::hash::{BuildHasher, RandomState};
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let noise = RandomState::new().hash_one(nanos);
    format!("{}{}-{noise:016x}", win_input::PIPE_PREFIX, std::process::id())
}

/// Serve the helper `helper_pid` on `name` until the pipe closes (the helper
/// quit or was stopped). Runs on its own thread.
pub fn serve(app: AppHandle, name: String, helper_pid: u32) {
    let Some(file) = connect(&name, helper_pid) else {
        crate::app_state::log_error("refine_link_failed", "-");
        return;
    };
    let mut reader = BufReader::new(&file);
    let mut writer = &file;
    loop {
        let mut line = String::new();
        match (&mut reader).take(MAX_LINE as u64 + 1).read_line(&mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let req = wire::decode::<Request>(&line);
        line.zeroize();
        let Some(mut req) = req else { return };
        let reply = answer(&app, &req);
        req.text.zeroize();
        if writer.write_all(wire::encode(&reply).as_bytes()).is_err() {
            return;
        }
    }
}

/// Open the helper's pipe and make sure the helper is the one serving it.
fn connect(name: &str, helper_pid: u32) -> Option<File> {
    let start = Instant::now();
    loop {
        if let Ok(file) = OpenOptions::new().read(true).write(true).open(name) {
            let mut server = 0u32;
            let h = HANDLE(file.as_raw_handle());
            let ok = unsafe { GetNamedPipeServerProcessId(h, &mut server) }.is_ok();
            return (ok && server == helper_pid).then_some(file);
        }
        if start.elapsed() > CONNECT_FOR {
            return None;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn answer(app: &AppHandle, req: &Request) -> Reply {
    if req.rev == ime_core::wire::WARM_UP && req.text.is_empty() {
        crate::windows::warm_up_provider(app);
        return Reply { session: req.session, rev: req.rev, text: None, error: None };
    }
    let ctx = game_context(req);
    let result = tauri::async_runtime::block_on(crate::outbound::refine_in(app, &req.text, Lang::Vi, Lang::En, &ctx));
    let (text, error) = match result {
        Ok(text) => (Some(text), None),
        Err(e) if e.code == "refine_off" => (None, None),
        Err(e) => {
            let lang = {
                use tauri::Manager;
                app.state::<crate::app_state::AppState>().settings_snapshot().ui_lang
            };
            (None, Some(crate::i18n::error_text(lang, &e.code, e.detail.as_deref())))
        }
    };
    Reply { session: req.session, rev: req.rev, text, error }
}

/// Most game terms sent with one sentence (a short sentence rarely has more).
const MAX_TERMS: usize = 12;

/// The game the helper is typing into, and that game's terms found in the
/// sentence, from the built-in game profiles (an unknown id gives nothing).
fn game_context(req: &Request) -> crate::translate::GameContext {
    let Some(game) = req.game.as_deref().and_then(ime_core::games::by_id) else {
        return crate::translate::GameContext::default();
    };
    crate::translate::GameContext { name: game.name.clone(), glossary: game.glossary(&req.text, MAX_TERMS) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn game_context_comes_from_the_built_in_profile_only() {
        let req = |game: Option<&str>| ime_core::wire::Request { session: 1, rev: 1, text: "đợi tốc biến rồi phá trụ".into(), game: game.map(String::from) };
        let ctx = super::game_context(&req(Some("lol")));
        assert_eq!(ctx.name, "League of Legends");
        assert!(ctx.glossary.iter().any(|(vi, en)| vi == "phá trụ" && en == "take turret"));
        assert_eq!(super::game_context(&req(Some("no-such-game"))), Default::default());
        assert_eq!(super::game_context(&req(None)), Default::default());
    }


    #[test]
    fn pipe_names_are_accepted_by_the_helper_and_differ() {
        let a = super::pipe_name();
        let b = super::pipe_name();
        assert_ne!(a, b);
        let args = |n: &str| vec!["app.exe".to_string(), win_input::PIPE_FLAG.to_string(), n.to_string()];
        assert_eq!(win_input::pipe_from_args(args(&a)), Some(a));
    }
}
