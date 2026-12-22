//! Messages between the direct-typing helper and the app, over the local pipe
//! (AI tier, design D4). One JSON object per line, capped in size.
//!
//! The helper never calls the network: it sends the Vietnamese sentence it is
//! showing, the app asks the user's AI connection and answers. `session` and
//! `rev` come back unchanged, so the helper can drop an answer that arrives
//! after the user typed another key.
//!
//! Two tiers share the link (2026-12-23): the AI sentence (✦) and a machine
//! translation (◆, DeepL / Google Cloud) for the live line. Requests flow on
//! one pipe and answers on another, so a fast machine answer never waits
//! behind a slow AI one.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Longest line either side accepts (the session buffer is capped far below).
pub const MAX_LINE: usize = 4096;

/// `rev` of a warm-up request: sent with empty text when a session starts,
/// so the app opens its HTTPS connection to the AI provider before the first
/// sentence (a bare request without key or text; found by the 2026-12-21 run:
/// the first sentence after start took over 1.5 s). A real request always has
/// typed text, so its revision is at least 1. The app answers with an empty
/// reply that the helper ignores.
pub const WARM_UP: u64 = 0;

/// Which translation a request asks for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    /// The whole sentence from the user's AI connection, with game context.
    #[default]
    Ai,
    /// A machine translation (DeepL / Google Cloud): the live line.
    Machine,
}

/// What the app can answer, sent with the warm-up reply at every session
/// start (settings may have changed since the last one).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Caps {
    /// An AI connection is enabled.
    pub ai: bool,
    /// A machine-translation connection is enabled.
    pub machine: bool,
    /// "Live AI": ask the AI at every word, not only when the user pauses.
    pub live_ai: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub session: u64,
    pub rev: u64,
    /// The sentence as the preview shows it in Vietnamese.
    pub text: String,
    /// The game profile of the window typed into (`games::by_id`), so the
    /// app can send that game's terms to the AI. Absent from older helpers.
    #[serde(default)]
    pub game: Option<String>,
    #[serde(default)]
    pub tier: Tier,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reply {
    pub session: u64,
    pub rev: u64,
    /// The AI sentence, when there is one.
    pub text: Option<String>,
    /// Why there is none, in words for the player. `None` with no `text`
    /// means AI refining is turned off: show nothing.
    pub error: Option<String>,
    #[serde(default)]
    pub tier: Tier,
    /// Only on the warm-up reply.
    #[serde(default)]
    pub caps: Option<Caps>,
}

/// One line, ending in `\n`. JSON escapes line breaks inside strings, so a
/// message can never span lines.
pub fn encode<T: Serialize>(msg: &T) -> String {
    let mut line = serde_json::to_string(msg).unwrap_or_default();
    line.push('\n');
    line
}

/// Parse one line; `None` for anything too long or malformed.
pub fn decode<T: DeserializeOwned>(line: &str) -> Option<T> {
    if line.len() > MAX_LINE {
        return None;
    }
    serde_json::from_str(line.trim_end_matches(['\r', '\n'])).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_on_one_line() {
        let req = Request { session: 3, rev: 7, text: "địch\nở \"bụi\"".into(), game: Some("lol".into()), tier: Tier::Machine };
        let line = encode(&req);
        assert_eq!(line.matches('\n').count(), 1, "exactly one line");
        assert_eq!(decode::<Request>(&line), Some(req));
        let reply = Reply { session: 3, rev: 7, text: Some("enemy in bush".into()), error: None, tier: Tier::Machine, caps: Some(Caps { ai: true, machine: true, live_ai: false }) };
        assert_eq!(decode::<Reply>(&encode(&reply)), Some(reply));
    }

    #[test]
    fn a_request_without_game_from_an_older_helper_still_reads() {
        let r: Request = decode("{\"session\":1,\"rev\":2,\"text\":\"x\"}").unwrap();
        assert_eq!(r.game, None);
        assert_eq!(r.tier, Tier::Ai);
    }

    #[test]
    fn rejects_garbage_and_oversized_lines() {
        assert_eq!(decode::<Request>("not json"), None);
        assert_eq!(decode::<Request>("{\"session\":1}"), None);
        let huge = encode(&Request { session: 1, rev: 1, text: "a".repeat(MAX_LINE), game: None, tier: Tier::Ai });
        assert_eq!(decode::<Request>(&huge), None);
    }
}
