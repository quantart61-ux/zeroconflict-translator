//! Typing session state machine (pure logic, no Win32).
//!
//! Off (no hook) -> Composing (hook installed) -> Committing -> Off.
//! There is no "armed without hook" state: without the hook the app cannot
//! know when the user starts typing.

use crate::phrases;
use std::time::{Duration, Instant};

/// A session with no key for this long is cancelled. Independent of any
/// AI debounce (there is none in the PoC).
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(30);
/// Hard cap on the typed buffer.
pub const MAX_CHARS: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Off,
    Composing,
    Committing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Backspace,
    Enter,
    Escape,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// Nothing visible changed.
    None,
    /// Preview must be redrawn.
    Render,
    /// Send exactly this text, then Enter. The session is now Committing.
    Commit(String),
    /// Session ended without sending.
    Cancel,
}

#[derive(Debug)]
pub struct Session {
    state: State,
    id: u64,
    revision: u64,
    buffer: String,
    last_key: Option<Instant>,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    pub fn new() -> Self {
        Self { state: State::Off, id: 0, revision: 0, buffer: String::new(), last_key: None }
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Start a session. Returns false if one is already running.
    pub fn start(&mut self, now: Instant) -> bool {
        if self.state != State::Off {
            return false;
        }
        self.state = State::Composing;
        self.id += 1;
        self.revision = 0;
        self.buffer.clear();
        self.last_key = Some(now);
        true
    }

    /// What the user typed so far.
    pub fn source(&self) -> &str {
        &self.buffer
    }

    /// The sentence shown in the preview, which is exactly what Enter sends.
    pub fn output(&self) -> String {
        phrases::lookup(&self.buffer).map(str::to_owned).unwrap_or_else(|| self.buffer.clone())
    }

    /// True when the shown sentence comes from the phrase table.
    pub fn is_phrase(&self) -> bool {
        phrases::lookup(&self.buffer).is_some()
    }

    pub fn on_key(&mut self, key: Key, now: Instant) -> Effect {
        if self.state != State::Composing {
            return Effect::None;
        }
        self.last_key = Some(now);
        match key {
            Key::Char(c) => {
                if c.is_control() || self.buffer.chars().count() >= MAX_CHARS {
                    return Effect::None;
                }
                self.buffer.push(c);
                self.revision += 1;
                Effect::Render
            }
            Key::Backspace => {
                if self.buffer.pop().is_some() {
                    self.revision += 1;
                    Effect::Render
                } else {
                    Effect::None
                }
            }
            Key::Escape => {
                self.end();
                Effect::Cancel
            }
            Key::Enter => {
                let snapshot = self.output();
                if snapshot.trim().is_empty() {
                    self.end();
                    return Effect::Cancel;
                }
                // Freeze: from here nothing can change what gets sent.
                self.state = State::Committing;
                self.buffer.clear();
                Effect::Commit(snapshot)
            }
        }
    }

    /// Cancel for an outside reason (focus change, idle, panic, error).
    pub fn cancel(&mut self) -> bool {
        if self.state == State::Off {
            return false;
        }
        self.end();
        true
    }

    /// Sending finished (successfully or not). Never retried.
    pub fn finish_commit(&mut self) {
        if self.state == State::Committing {
            self.end();
        }
    }

    pub fn idle_expired(&self, now: Instant) -> bool {
        self.state == State::Composing && self.last_key.is_some_and(|t| now.duration_since(t) >= IDLE_TIMEOUT)
    }

    fn end(&mut self) {
        self.state = State::Off;
        self.buffer.clear();
        self.last_key = None;
    }
}

/// Split `text` into UTF-16 chunks of at most `max_units`, never splitting a
/// surrogate pair (a character outside the BMP).
pub fn utf16_chunks(text: &str, max_units: usize) -> Vec<Vec<u16>> {
    let max_units = max_units.max(2);
    let mut chunks = Vec::new();
    let mut cur: Vec<u16> = Vec::new();
    let mut buf = [0u16; 2];
    for c in text.chars() {
        let units = c.encode_utf16(&mut buf);
        if cur.len() + units.len() > max_units {
            chunks.push(std::mem::take(&mut cur));
        }
        cur.extend_from_slice(units);
    }
    if !cur.is_empty() {
        chunks.push(cur);
    }
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(s: &mut Session, text: &str, now: Instant) {
        for c in text.chars() {
            s.on_key(Key::Char(c), now);
        }
    }

    #[test]
    fn full_cycle_off_composing_committing_off() {
        let now = Instant::now();
        let mut s = Session::new();
        assert_eq!(s.state(), State::Off);
        assert!(s.start(now));
        assert!(!s.start(now), "second start while composing is refused");
        typed(&mut s, "vi", now);
        assert!(s.is_phrase());
        assert_eq!(s.on_key(Key::Enter, now), Effect::Commit("Đi rừng đi, mid nguy hiểm rồi!".into()));
        assert_eq!(s.state(), State::Committing);
        // Keys during commit change nothing.
        assert_eq!(s.on_key(Key::Char('x'), now), Effect::None);
        s.finish_commit();
        assert_eq!(s.state(), State::Off);
        assert_eq!(s.source(), "");
    }

    #[test]
    fn unknown_text_is_sent_as_typed() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        typed(&mut s, "hello", now);
        assert!(!s.is_phrase());
        assert_eq!(s.on_key(Key::Enter, now), Effect::Commit("hello".into()));
    }

    #[test]
    fn backspace_and_revision() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        typed(&mut s, "ab", now);
        assert_eq!(s.revision(), 2);
        assert_eq!(s.on_key(Key::Backspace, now), Effect::Render);
        assert_eq!(s.source(), "a");
        assert_eq!(s.revision(), 3);
        s.on_key(Key::Backspace, now);
        assert_eq!(s.on_key(Key::Backspace, now), Effect::None);
    }

    #[test]
    fn enter_on_empty_cancels_without_sending() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        assert_eq!(s.on_key(Key::Enter, now), Effect::Cancel);
        assert_eq!(s.state(), State::Off);
    }

    #[test]
    fn escape_and_outside_cancel() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        typed(&mut s, "x", now);
        assert_eq!(s.on_key(Key::Escape, now), Effect::Cancel);
        assert_eq!(s.state(), State::Off);
        assert!(!s.cancel());
        s.start(now);
        assert!(s.cancel());
        assert_eq!(s.source(), "");
    }

    #[test]
    fn each_session_gets_a_new_id() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        let first = s.id();
        s.cancel();
        s.start(now);
        assert_eq!(s.id(), first + 1);
    }

    #[test]
    fn idle_timeout_only_while_composing() {
        let t0 = Instant::now();
        let mut s = Session::new();
        assert!(!s.idle_expired(t0 + IDLE_TIMEOUT));
        s.start(t0);
        assert!(!s.idle_expired(t0 + IDLE_TIMEOUT - Duration::from_millis(1)));
        assert!(s.idle_expired(t0 + IDLE_TIMEOUT));
        s.on_key(Key::Char('a'), t0 + Duration::from_secs(20));
        assert!(!s.idle_expired(t0 + IDLE_TIMEOUT));
    }

    #[test]
    fn buffer_is_capped_and_ignores_control_chars() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        s.on_key(Key::Char('\u{7}'), now);
        assert_eq!(s.source(), "");
        typed(&mut s, &"a".repeat(MAX_CHARS + 10), now);
        assert_eq!(s.source().chars().count(), MAX_CHARS);
    }

    #[test]
    fn chunks_never_split_surrogate_pairs() {
        let text = "a𠮷b𠀋cd";
        for max in 2..6 {
            let chunks = utf16_chunks(text, max);
            for chunk in &chunks {
                assert!(chunk.len() <= max);
                assert!(String::from_utf16(chunk).is_ok(), "chunk split a surrogate pair at max={max}");
            }
            let joined: Vec<u16> = chunks.concat();
            assert_eq!(String::from_utf16(&joined).unwrap(), text);
        }
    }

    #[test]
    fn chunks_of_empty_text() {
        assert!(utf16_chunks("", 8).is_empty());
    }
}
