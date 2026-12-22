//! Pure core of the translating input method (see docs/IME_ARCHITECTURE.md).
//!
//! No Win32, no async, no network, no disk: everything here is plain logic
//! that runs on every key press and is covered by unit tests.
//! - `telex`: Telex keys -> Vietnamese, and back (for Backspace).
//! - `lexicon`: the embedded game-chat lexicon (JSON data, not code).
//! - `translate`: the fast tier (longest phrase, language vote, particles).
//! - `games`: per-game word lists layered over the lexicon, found by exe name or title.
//! - `grammar`: light word-order and word-form rules on the matched words.
//! - `session`: the typing session state machine (Off -> Composing -> Committing).
//! - `wire`: helper <-> app messages for the AI tier (JSON lines).
//! - `samples`: fixed sentences for output-path tests (`;vi`, `;ko`...).

pub mod games;
pub mod grammar;
pub mod lexicon;
pub mod normalize;
pub mod samples;
pub mod session;
pub mod telex;
pub mod translate;
pub mod wire;
