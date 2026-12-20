//! Messages between the direct-typing helper and the app, over the local pipe
//! (AI tier, design D4). One JSON object per line, capped in size.
//!
//! The helper never calls the network: it sends the Vietnamese sentence it is
//! showing, the app asks the user's AI connection and answers. `session` and
//! `rev` come back unchanged, so the helper can drop an answer that arrives
//! after the user typed another key.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Longest line either side accepts (the session buffer is capped far below).
pub const MAX_LINE: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub session: u64,
    pub rev: u64,
    /// The sentence as the preview shows it in Vietnamese.
    pub text: String,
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
        let req = Request { session: 3, rev: 7, text: "địch\nở \"bụi\"".into() };
        let line = encode(&req);
        assert_eq!(line.matches('\n').count(), 1, "exactly one line");
        assert_eq!(decode::<Request>(&line), Some(req));
        let reply = Reply { session: 3, rev: 7, text: Some("enemy in bush".into()), error: None };
        assert_eq!(decode::<Reply>(&encode(&reply)), Some(reply));
    }

    #[test]
    fn rejects_garbage_and_oversized_lines() {
        assert_eq!(decode::<Request>("not json"), None);
        assert_eq!(decode::<Request>("{\"session\":1}"), None);
        let huge = encode(&Request { session: 1, rev: 1, text: "a".repeat(MAX_LINE) });
        assert_eq!(decode::<Request>(&huge), None);
    }
}
