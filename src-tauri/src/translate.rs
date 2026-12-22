//! Translate through the user's API connections in order (failover): if the first
//! one is out of quota, rate-limited, has a bad key or is down, the next one is
//! tried within the same 5 s budget. Each attempt updates health and usage.

use crate::app_state::{AppState, log_error};
use crate::core::lang::Lang;
use crate::core::settings::Connection;
use crate::providers::{
    DEFAULT_TIMEOUT_MS, TranslationError, TranslationRequest, TranslationResponse, execute, execute_once,
};
use crate::{health, usage};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

/// Never start an attempt with less time than this.
const MIN_ATTEMPT: Duration = Duration::from_millis(800);
/// Time kept back for a backup connection when the first one hangs.
const BACKUP_RESERVE: Duration = Duration::from_millis(1500);

/// One call on one connection (no cooldown check: the Settings test uses it to
/// try a connection on demand). Records health, usage and the error log.
pub async fn attempt(app: &AppHandle, conn: &Connection, req: &TranslationRequest) -> Result<TranslationResponse, TranslationError> {
    run(app, conn, req, true).await
}

/// `retry`: one retry of a transient failure. Off when a backup connection is
/// waiting: switching is faster than trying a failing server again.
async fn run(app: &AppHandle, conn: &Connection, req: &TranslationRequest, retry: bool) -> Result<TranslationResponse, TranslationError> {
    let state = app.state::<AppState>();
    let started = Instant::now();
    let result = match state.provider_for(conn) {
        Ok(p) if retry => execute(p.as_ref(), req).await,
        Ok(p) => execute_once(p.as_ref(), req).await,
        Err(e) => Err(e),
    };
    health::record(app, &conn.id, result.as_ref().map(|_| started.elapsed()));
    match &result {
        Ok(_) => usage::record_success(app, &conn.id),
        Err(e) => {
            log_error(e.code(), conn.kind.id());
            if *e == TranslationError::QuotaExhausted {
                usage::mark_exhausted(app, conn);
            }
        }
    }
    result
}

/// Translate with the first connection that works. The error returned when all
/// fail is the first connection's (the one the user should fix first).
pub async fn translate(
    app: &AppHandle,
    text: &str,
    source: Option<Lang>,
    target: Lang,
) -> Result<TranslationResponse, TranslationError> {
    translate_in(app, text, source, target, &GameContext::default()).await
}

/// The game a sentence is typed in, for LLM providers: its name and the
/// terms of that game found in the sentence (direct typing).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameContext {
    /// Overrides the game name from Settings when not empty.
    pub name: String,
    pub glossary: Vec<(String, String)>,
}

/// `translate` with a game context.
pub async fn translate_in(
    app: &AppHandle,
    text: &str,
    source: Option<Lang>,
    target: Lang,
    ctx: &GameContext,
) -> Result<TranslationResponse, TranslationError> {
    translate_tier(app, text, source, target, ctx, Tier::Any).await
}

/// Which connections a call may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tier {
    /// All of them, in the user's order (the bar, copy reading).
    Any,
    /// AI connections only (direct typing's ✦ sentence, with game context).
    Ai,
    /// Machine translation only (direct typing's live ◆ line).
    Machine,
}

impl Tier {
    pub fn allows(self, conn: &Connection) -> bool {
        match self {
            Tier::Any => true,
            Tier::Ai => !conn.kind.is_machine(),
            Tier::Machine => conn.kind.is_machine(),
        }
    }
}

/// The user has an enabled connection this tier can use.
pub fn tier_available(app: &AppHandle, tier: Tier) -> bool {
    app.state::<AppState>().settings_snapshot().active_connections().any(|c| tier.allows(c))
}

/// `translate_in` on the connections of one tier.
pub async fn translate_tier(
    app: &AppHandle,
    text: &str,
    source: Option<Lang>,
    target: Lang,
    ctx: &GameContext,
    tier: Tier,
) -> Result<TranslationResponse, TranslationError> {
    let settings = app.state::<AppState>().settings_snapshot();
    let conns: Vec<Connection> = settings.active_connections().filter(|c| tier.allows(c)).cloned().collect();
    if conns.is_empty() {
        return Err(TranslationError::InvalidConfig("no_connection".into()));
    }
    let deadline = Instant::now() + Duration::from_millis(DEFAULT_TIMEOUT_MS);
    let mut first_err: Option<TranslationError> = None;
    for (i, conn) in conns.iter().enumerate() {
        // Cooling down: answer for it at once, without touching the network.
        if let Err(e) = health::check_cooldown(app, &conn.id) {
            first_err.get_or_insert(e);
            continue;
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left < MIN_ATTEMPT {
            first_err.get_or_insert(TranslationError::Timeout);
            break;
        }
        let has_backup = conns[i + 1..].iter().any(|c| health::check_cooldown(app, &c.id).is_ok());
        let budget = if has_backup { left.saturating_sub(BACKUP_RESERVE).max(MIN_ATTEMPT).min(left) } else { left };
        let req = TranslationRequest {
            text: text.to_string(),
            source_lang: source,
            target_lang: target,
            game_tone: true,
            game: if ctx.name.is_empty() { settings.game_name.clone() } else { ctx.name.clone() },
            glossary: ctx.glossary.clone(),
            timeout_ms: u64::try_from(budget.as_millis()).unwrap_or(DEFAULT_TIMEOUT_MS),
        };
        match run(app, conn, &req, !has_backup).await {
            Ok(resp) => return Ok(resp),
            Err(e) if !e.allows_failover() => return Err(e),
            Err(e) => {
                first_err.get_or_insert(e);
            }
        }
    }
    Err(first_err.unwrap_or(TranslationError::Timeout))
}

/// Error detail shown to the user: for a used-up daily quota, when it refills
/// (UTC ms, formatted in local time by the UI).
pub fn user_detail(e: &TranslationError) -> Option<String> {
    match e {
        TranslationError::QuotaExhausted => Some(usage::next_reset_ms().to_string()),
        _ => e.detail().map(str::to_string),
    }
}
