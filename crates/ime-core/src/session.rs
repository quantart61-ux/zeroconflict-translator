//! Typing session state machine (pure logic, no Win32).
//!
//! Off (no hook) -> Composing (hook installed) -> Committing -> Off.
//! There is no "armed without hook" state: without the hook the app cannot
//! know when the user starts typing.

use crate::games::Game;
use crate::samples;
use crate::telex;
use crate::translate::{self, Translation};
use std::time::{Duration, Instant};
use zeroize::Zeroize;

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
    /// Ctrl+Backspace: delete the last word.
    DeleteWord,
    Enter,
    /// Shift+Enter: send the Vietnamese sentence as shown, untranslated.
    EnterOriginal,
    Escape,
    /// A key that types nothing here (arrows, Delete, a dead key...). It is
    /// held back from the game and the preview says so.
    Unsupported,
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

/// What the preview shows, and what Enter does with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// ✦ The AI sentence for exactly this text: Enter sends it.
    Ai,
    /// ● A verified local translation (`Translation::complete`): Enter sends it.
    Local,
    /// ○ No complete translation yet: Enter sends nothing, Shift+Enter sends
    /// the Vietnamese sentence.
    None,
}

/// The AI tier for the sentence as it is now (see `Session::ai`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ai {
    /// Not asked (every word known, AI off, or the user is still typing).
    None,
    /// Asked; the answer has not come back yet.
    Waiting,
    /// The preview shows the AI sentence; Enter sends it.
    Ready,
    /// No answer, with the reason for the player.
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum AiSlot {
    Waiting,
    Ready(String),
    Failed(String),
}

#[derive(Debug)]
pub struct Session {
    state: State,
    id: u64,
    revision: u64,
    buffer: String,
    last_key: Option<Instant>,
    /// The last key was one that does nothing in a session.
    notice: bool,
    /// The last key was Enter while there was no complete translation.
    blocked: bool,
    /// The game profile of the window the session types into.
    game: Option<&'static Game>,
    /// AI tier state and the revision it belongs to. Any key press makes it
    /// stale, so a late answer can never replace newer typing.
    ai: Option<(u64, AiSlot)>,
    /// Telex or VNI: how the typed keys are read.
    method: telex::Method,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    pub fn new() -> Self {
        Self { state: State::Off, id: 0, revision: 0, buffer: String::new(), last_key: None, notice: false, blocked: false, game: None, ai: None, method: telex::Method::Telex }
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    /// True right after a key that does nothing in a session.
    pub fn notice(&self) -> bool {
        self.notice
    }

    /// True right after Enter was refused because there is no complete
    /// translation (`Status::None`).
    pub fn blocked(&self) -> bool {
        self.blocked
    }

    pub fn game(&self) -> Option<&'static Game> {
        self.game
    }

    pub fn method(&self) -> telex::Method {
        self.method
    }

    /// Read typed keys as Telex or VNI (a setting; kept across sessions).
    pub fn set_method(&mut self, method: telex::Method) {
        self.method = method;
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Start a session. Returns false if one is already running.
    pub fn start(&mut self, now: Instant) -> bool {
        self.start_for(now, None)
    }

    /// Start a session typing into a window with this game profile.
    pub fn start_for(&mut self, now: Instant, game: Option<&'static Game>) -> bool {
        if self.state != State::Off {
            return false;
        }
        self.game = game;
        self.ai = None;
        self.blocked = false;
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

    /// What the preview shows. `view().text` is exactly what Enter sends.
    ///
    /// Text starting with `;` picks a fixed sample sentence (output-path
    /// tests: `;vi`, `;ko`, `;zh`...); anything else goes through the fast
    /// lexicon translator.
    pub fn view(&self) -> Translation {
        match self.buffer.strip_prefix(';') {
            Some(key) => Translation {
                source: self.buffer.clone(),
                text: samples::lookup(key).unwrap_or(key).to_owned(),
                unknown: Vec::new(),
                complete: true,
            },
            None => {
                let fast = translate::translate_with(&self.buffer, self.game, self.method);
                match self.slot() {
                    Some(AiSlot::Ready(text)) => Translation { source: fast.source, text: text.clone(), unknown: Vec::new(), complete: true },
                    _ => fast,
                }
            }
        }
    }

    fn slot(&self) -> Option<&AiSlot> {
        self.ai.as_ref().filter(|(rev, _)| *rev == self.revision).map(|(_, slot)| slot)
    }

    /// ✦ / ● / ○ for the sentence as it is now.
    pub fn status(&self) -> Status {
        if matches!(self.slot(), Some(AiSlot::Ready(_))) {
            Status::Ai
        } else if self.view().complete {
            Status::Local
        } else {
            Status::None
        }
    }

    /// The AI tier for the sentence as it is now.
    pub fn ai(&self) -> Ai {
        match self.slot() {
            None => Ai::None,
            Some(AiSlot::Waiting) => Ai::Waiting,
            Some(AiSlot::Ready(_)) => Ai::Ready,
            Some(AiSlot::Failed(why)) => Ai::Failed(why.clone()),
        }
    }

    /// What to ask the AI about, once the user pauses: `(revision, Vietnamese
    /// sentence)`. Only while composing, only when there is no complete local
    /// translation (`Status::None`), and only once per revision.
    pub fn refine_request(&self) -> Option<(u64, String)> {
        if self.state != State::Composing || self.buffer.starts_with(';') || self.slot().is_some() {
            return None;
        }
        let fast = translate::translate_with(&self.buffer, self.game, self.method);
        (!fast.complete && !fast.source.trim().is_empty()).then_some((self.revision, fast.source))
    }

    /// The request for `rev` went out.
    pub fn refine_sent(&mut self, rev: u64) {
        if rev == self.revision && self.state == State::Composing {
            self.ai = Some((rev, AiSlot::Waiting));
        }
    }

    /// The answer for `rev`: the AI sentence, or why there is none. `None`
    /// clears the line (AI turned off). Returns true when the preview must be
    /// redrawn; an answer for an older revision is dropped.
    pub fn refine_done(&mut self, rev: u64, result: Option<Result<String, String>>) -> bool {
        if rev != self.revision || self.state != State::Composing {
            return false;
        }
        self.ai = match result {
            Some(Ok(text)) if !text.trim().is_empty() => Some((rev, AiSlot::Ready(text))),
            Some(Ok(_)) => Some((rev, AiSlot::Failed(String::new()))),
            Some(Err(why)) => Some((rev, AiSlot::Failed(why))),
            None => None,
        };
        true
    }

    /// The sentence Enter would send.
    pub fn output(&self) -> String {
        self.view().text
    }

    pub fn on_key(&mut self, key: Key, now: Instant) -> Effect {
        if self.state != State::Composing {
            return Effect::None;
        }
        self.last_key = Some(now);
        self.notice = false;
        self.blocked = false;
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
                if self.buffer.is_empty() {
                    return Effect::None;
                }
                let start = self.buffer.rfind(' ').map_or(0, |i| i + 1);
                let word = &self.buffer[start..];
                if word.is_empty() || self.buffer.starts_with(';') {
                    self.buffer.pop();
                } else {
                    // Delete one shown letter (á, ư, đ...), not one key.
                    let kept = telex::delete_last_letter_with(self.method, word);
                    self.buffer.truncate(start);
                    self.buffer.push_str(&kept);
                }
                self.revision += 1;
                Effect::Render
            }
            Key::DeleteWord => {
                if self.buffer.is_empty() {
                    return Effect::None;
                }
                let trimmed = self.buffer.trim_end().len();
                let start = self.buffer[..trimmed].rfind(' ').map_or(0, |i| i + 1);
                self.buffer.truncate(start);
                self.revision += 1;
                Effect::Render
            }
            Key::Unsupported => {
                self.notice = true;
                Effect::Render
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
                if self.status() == Status::None {
                    // Never send words put side by side as a translation.
                    self.blocked = true;
                    return Effect::Render;
                }
                self.freeze(snapshot)
            }
            Key::EnterOriginal => {
                let original = self.view().source;
                if original.trim().is_empty() {
                    self.end();
                    return Effect::Cancel;
                }
                self.freeze(original)
            }
        }
    }

    /// Freeze: from here nothing can change what gets sent.
    fn freeze(&mut self, text: String) -> Effect {
        self.state = State::Committing;
        self.buffer.zeroize();
        self.wipe_ai();
        Effect::Commit(text)
    }

    fn wipe_ai(&mut self) {
        if let Some((_, AiSlot::Ready(t) | AiSlot::Failed(t))) = self.ai.as_mut() {
            t.zeroize();
        }
        self.ai = None;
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
        self.wipe_ai();
        // Wipe the typed text, not only forget it (CLAUDE.md: RAM only).
        self.buffer.zeroize();
        self.notice = false;
        self.blocked = false;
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
        typed(&mut s, ";vi", now);
        assert_eq!(s.on_key(Key::Enter, now), Effect::Commit("Đi rừng đi, mid nguy hiểm rồi!".into()));
        assert_eq!(s.state(), State::Committing);
        // Keys during commit change nothing.
        assert_eq!(s.on_key(Key::Char('x'), now), Effect::None);
        s.finish_commit();
        assert_eq!(s.state(), State::Off);
        assert_eq!(s.source(), "");
    }

    #[test]
    fn telex_is_translated_and_enter_sends_the_english() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        typed(&mut s, "ddi", now);
        assert_eq!(s.view().text, "go");
        typed(&mut s, " rwngf", now);
        assert_eq!(s.view().source, "đi rừng");
        assert_eq!(s.on_key(Key::Enter, now), Effect::Commit("go jungle".into()));
    }

    #[test]
    fn enter_sends_nothing_without_a_complete_translation() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        typed(&mut s, "xyzw", now);
        assert_eq!(s.status(), Status::None);
        assert_eq!(s.on_key(Key::Enter, now), Effect::Render, "refused, preview explains");
        assert!(s.blocked());
        assert_eq!(s.state(), State::Composing, "the text is kept");
        assert_eq!(s.source(), "xyzw");
        typed(&mut s, " ", now);
        assert!(!s.blocked(), "the hint goes with the next key");
    }

    #[test]
    fn word_by_word_sentence_is_not_sent() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        typed(&mut s, "tooi muoons ddi rwngf", now);
        assert_eq!(s.status(), Status::None);
        assert_eq!(s.on_key(Key::Enter, now), Effect::Render);
        let (rev, text) = s.refine_request().expect("no complete translation: ask the AI");
        assert_eq!(text, "tôi muốn đi rừng");
        s.refine_sent(rev);
        s.refine_done(rev, Some(Ok("I want to go jungle".into())));
        assert_eq!(s.status(), Status::Ai);
        assert_eq!(s.on_key(Key::Enter, now), Effect::Commit("I want to go jungle".into()));
    }

    #[test]
    fn shift_enter_sends_the_vietnamese_as_shown() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        typed(&mut s, "tooi muoons ddi rwngf", now);
        assert_eq!(s.on_key(Key::EnterOriginal, now), Effect::Commit("tôi muốn đi rừng".into()));
        assert_eq!(s.state(), State::Committing);
        assert_eq!(s.source(), "", "wiped once frozen");
        s.finish_commit();
        s.start(now);
        assert_eq!(s.on_key(Key::EnterOriginal, now), Effect::Cancel, "nothing typed: nothing sent");
    }

    #[test]
    fn a_complete_local_translation_is_sent_at_once() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        typed(&mut s, "tooi khoong ddi", now);
        assert_eq!(s.status(), Status::Local);
        assert!(s.refine_request().is_none(), "no AI needed");
        assert_eq!(s.on_key(Key::Enter, now), Effect::Commit("I don't go".into()));
    }

    #[test]
    fn ai_failure_keeps_enter_blocked() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        typed(&mut s, "ddi xyzw", now);
        let (rev, _) = s.refine_request().unwrap();
        s.refine_sent(rev);
        s.refine_done(rev, Some(Err("timeout".into())));
        assert_eq!(s.status(), Status::None);
        assert_eq!(s.on_key(Key::Enter, now), Effect::Render, "never the half-translated sentence");
    }

    #[test]
    fn only_particles_cancels_on_enter() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        typed(&mut s, "nhes", now);
        assert_eq!(s.on_key(Key::Enter, now), Effect::Cancel);
    }

    #[test]
    fn vni_typing_reads_digits_as_marks() {
        let now = Instant::now();
        let mut s = Session::new();
        s.set_method(telex::Method::Vni);
        s.start(now);
        for c in "to6i kho6ng hie63u".chars() {
            s.on_key(Key::Char(c), now);
        }
        assert_eq!(s.view().source, "tôi không hiểu");
        assert_eq!(s.output(), "I don't understand");
        s.on_key(Key::Backspace, now);
        assert_eq!(s.view().source, "tôi không hiể", "one shown letter goes");
    }

    #[test]
    fn a_session_uses_the_game_profile_it_started_with() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start_for(now, crate::games::by_id("pubg"));
        assert_eq!(s.game().map(|g| g.id.as_str()), Some("pubg"));
        typed(&mut s, "cuwus tooi", now);
        assert_eq!(s.on_key(Key::Enter, now), Effect::Commit("revive me".into()));
        s.finish_commit();
        s.start(now);
        assert!(s.game().is_none(), "the next session starts without it");
    }

    #[test]
    fn ai_answer_replaces_the_preview_only_for_the_same_revision() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        typed(&mut s, "ddi xyzw", now);
        let (rev, text) = s.refine_request().expect("unknown word: ask the AI");
        assert_eq!(text, "đi xyzw", "the Vietnamese sentence goes to the AI, not raw keys");
        s.refine_sent(rev);
        assert_eq!(s.ai(), Ai::Waiting);
        assert!(s.refine_request().is_none(), "asked once per revision");
        assert!(s.refine_done(rev, Some(Ok("go xyzw now".into()))));
        assert_eq!(s.ai(), Ai::Ready);
        assert_eq!(s.view().text, "go xyzw now");
        assert!(s.view().unknown.is_empty());
        assert_eq!(s.on_key(Key::Enter, now), Effect::Commit("go xyzw now".into()), "Enter sends what is shown");
    }

    #[test]
    fn late_ai_answers_are_dropped() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        typed(&mut s, "ddi xyzw", now);
        let (rev, _) = s.refine_request().unwrap();
        s.refine_sent(rev);
        typed(&mut s, "a", now);
        assert_eq!(s.ai(), Ai::None, "a key press makes the wait stale");
        assert!(!s.refine_done(rev, Some(Ok("old".into()))));
        assert_eq!(s.view().text, "go xyzwa");
        s.cancel();
        assert!(!s.refine_done(s.revision(), Some(Ok("x".into()))), "nothing after the session ends");
    }

    #[test]
    fn no_ai_when_every_word_is_known_and_failures_keep_the_fast_sentence() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        typed(&mut s, "ddi rwngf", now);
        assert!(s.refine_request().is_none());
        typed(&mut s, " xyzw", now);
        let (rev, _) = s.refine_request().unwrap();
        s.refine_sent(rev);
        s.refine_done(rev, Some(Err("timeout".into())));
        assert_eq!(s.ai(), Ai::Failed("timeout".into()));
        assert_eq!(s.view().text, "go jungle xyzw");
        s.refine_done(rev, None);
        assert_eq!(s.ai(), Ai::None, "AI turned off: nothing shown");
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
    fn backspace_deletes_shown_letters_and_ctrl_backspace_a_word() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        typed(&mut s, "ddi rwngf", now);
        s.on_key(Key::Backspace, now);
        assert_eq!(s.view().source, "đi rừn");
        typed(&mut s, "g", now);
        assert_eq!(s.view().source, "đi rừng", "the tone survives the edit");
        s.on_key(Key::DeleteWord, now);
        assert_eq!(s.view().source, "đi");
        typed(&mut s, " ", now);
        s.on_key(Key::DeleteWord, now);
        assert_eq!(s.source(), "");
        assert_eq!(s.on_key(Key::DeleteWord, now), Effect::None);
    }

    #[test]
    fn unsupported_key_shows_a_notice_until_the_next_key() {
        let now = Instant::now();
        let mut s = Session::new();
        s.start(now);
        assert_eq!(s.on_key(Key::Unsupported, now), Effect::Render);
        assert!(s.notice());
        typed(&mut s, "a", now);
        assert!(!s.notice());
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
