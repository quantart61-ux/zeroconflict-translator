//! AI and machine-translation tiers for direct typing, app side (design D4,
//! CLAUDE.md rule 7a).
//!
//! The helper holds no API key and never calls the network. It sends the
//! Vietnamese sentence it shows over a local pipe; this side translates it
//! with the user's own connections (`outbound::refine_in` for the ✦ AI
//! sentence, `outbound::machine_in` for the ◆ live line: same filters, cache
//! and 5 s timeout as the bar) and answers on a second pipe with the
//! translation or the reason there is none.
//!
//! Who is on the other end is checked: each pipe's server must be the helper
//! process this app just started (by process id). The text lives in RAM only
//! and is never logged.

use crate::core::lang::Lang;
use crate::translate::{Tier as AppTier, tier_available};
use ime_core::wire::{self, Caps, MAX_LINE, Reply, Request, Tier};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, mpsc};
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
///
/// Requests come on `name`, answers go back on `reply_pipe(name)`. Each
/// request is answered on its own task, so a machine translation that comes
/// back in 300 ms is never stuck behind an AI answer that takes seconds.
pub fn serve(app: AppHandle, name: String, helper_pid: u32) {
    let (Some(requests), Some(replies)) =
        (connect(&name, helper_pid), connect(&win_input::reply_pipe(&name), helper_pid))
    else {
        crate::app_state::log_error("refine_link_failed", "-");
        return;
    };
    let (tx, rx) = mpsc::channel::<Reply>();
    std::thread::spawn(move || {
        let mut writer = &replies;
        while let Ok(reply) = rx.recv() {
            let mut line = wire::encode(&reply);
            let ok = writer.write_all(line.as_bytes()).is_ok();
            line.zeroize();
            if !ok {
                return;
            }
        }
    });
    let newest = Arc::new(Newest::default());
    let mut reader = BufReader::new(&requests);
    loop {
        let mut line = String::new();
        match (&mut reader).take(MAX_LINE as u64 + 1).read_line(&mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let req = wire::decode::<Request>(&line);
        line.zeroize();
        let Some(req) = req else { return };
        newest.saw(&req);
        let (app, tx, newest) = (app.clone(), tx.clone(), newest.clone());
        tauri::async_runtime::spawn(async move {
            let mut req = req;
            if let Some(reply) = answer(&app, &req, &newest).await {
                let _ = tx.send(reply);
            }
            req.text.zeroize();
        });
    }
}

/// Open one of the helper's pipes and make sure the helper is the one serving it.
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

/// The newest revision asked per tier: a request the player has already
/// typed past is not sent to the network (it would only cost quota).
#[derive(Default)]
struct Newest(Mutex<HashMap<(u64, Tier), u64>>);

impl Newest {
    fn saw(&self, req: &Request) {
        if let Ok(mut m) = self.0.lock() {
            let rev = m.entry((req.session, req.tier)).or_insert(0);
            *rev = (*rev).max(req.rev);
        }
    }

    fn is_stale(&self, req: &Request) -> bool {
        self.0.lock().map(|m| m.get(&(req.session, req.tier)).is_some_and(|newest| *newest > req.rev)).unwrap_or(false)
    }
}

/// What the app can answer right now (sent with every warm-up reply).
fn caps(app: &AppHandle) -> Caps {
    use tauri::Manager;
    let live_ai = app.state::<crate::app_state::AppState>().settings_snapshot().live_ai;
    Caps { ai: tier_available(app, AppTier::Ai), machine: tier_available(app, AppTier::Machine), live_ai }
}

/// Open the machine-translation connection before the first word.
fn warm_up_machine(app: &AppHandle) {
    use tauri::Manager;
    let state = app.state::<crate::app_state::AppState>();
    let Some(kind) = state.settings_snapshot().active_connections().find(|c| c.kind.is_machine()).map(|c| c.kind) else { return };
    for origin in crate::providers::http::machine_warm_up_origins(kind.id()) {
        tauri::async_runtime::spawn(crate::providers::http::warm_up(state.http.clone(), origin));
    }
}

/// `None`: no answer (a request the player already typed past).
async fn answer(app: &AppHandle, req: &Request, newest: &Newest) -> Option<Reply> {
    let reply = |text: Option<String>, error: Option<String>| Reply { session: req.session, rev: req.rev, text, error, tier: req.tier, caps: None };
    if req.rev == ime_core::wire::WARM_UP && req.text.is_empty() {
        crate::windows::warm_up_provider(app);
        warm_up_machine(app);
        return Some(Reply { caps: Some(caps(app)), ..reply(None, None) });
    }
    if newest.is_stale(req) {
        return None;
    }
    let ctx = game_context(req);
    let result = match req.tier {
        Tier::Ai => crate::outbound::refine_in(app, &req.text, Lang::Vi, Lang::En, &ctx).await,
        Tier::Machine => {
            if !tier_available(app, AppTier::Machine) {
                // No machine connection any more: the helper stops asking.
                return Some(reply(None, None));
            }
            crate::outbound::machine_in(app, &req.text, Lang::Vi, Lang::En, &ctx).await
        }
    };
    Some(match result {
        Ok(text) => reply(Some(text), None),
        Err(e) if e.code == "refine_off" => reply(None, None),
        Err(e) => {
            let lang = {
                use tauri::Manager;
                app.state::<crate::app_state::AppState>().settings_snapshot().ui_lang
            };
            reply(None, Some(crate::i18n::error_text(lang, &e.code, e.detail.as_deref())))
        }
    })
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
        let req = |game: Option<&str>| ime_core::wire::Request { session: 1, rev: 1, text: "đợi tốc biến rồi phá trụ".into(), game: game.map(String::from), tier: ime_core::wire::Tier::Ai };
        let ctx = super::game_context(&req(Some("lol")));
        assert_eq!(ctx.name, "League of Legends");
        assert!(ctx.glossary.iter().any(|(vi, en)| vi == "phá trụ" && en == "take turret"));
        assert_eq!(super::game_context(&req(Some("no-such-game"))), Default::default());
        assert_eq!(super::game_context(&req(None)), Default::default());
    }


    #[test]
    fn only_the_newest_request_of_a_tier_goes_out() {
        use ime_core::wire::{Request, Tier};
        let n = super::Newest::default();
        let r = |session, rev, tier| Request { session, rev, text: String::new(), game: None, tier };
        n.saw(&r(1, 3, Tier::Ai));
        n.saw(&r(1, 5, Tier::Ai));
        n.saw(&r(1, 4, Tier::Machine));
        assert!(n.is_stale(&r(1, 3, Tier::Ai)));
        assert!(!n.is_stale(&r(1, 5, Tier::Ai)));
        assert!(!n.is_stale(&r(1, 4, Tier::Machine)), "tiers are counted apart");
        assert!(!n.is_stale(&r(2, 1, Tier::Ai)), "a new session starts over");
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
