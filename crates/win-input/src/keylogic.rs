//! Pure decision logic of the keyboard hook: for each key event, pass it to
//! the game or hold it back, and what to tell the session. No Win32 calls, so
//! the guarantees below are proven by unit tests instead of hoped for.
//!
//! Invariants (tested):
//! 1. A key-up is held back only if its key-down was held back. So the game
//!    can get an extra release (harmless) but never misses one: no key can be
//!    left stuck down in the game.
//! 2. Shift, Ctrl, Alt and Caps Lock always pass.
//! 3. Keys already down when the session starts do not type: their
//!    auto-repeat is held back and their release passes.
//! 4. Enter stops capturing at once when it will send: Shift+Enter, or Enter
//!    while the app says the sentence is complete (`set_enter_sends`). Keys
//!    typed right after it then reach the game instead of a queue that the
//!    commit throws away. Enter on an incomplete sentence keeps capturing, so
//!    the player can go on typing; if the app's view was stale, it calls
//!    `resume` (Enter refused) or `stop` (Enter accepted). After a stop nothing
//!    new is held back; only the release (and auto-repeat) of keys already
//!    held back, so the app can wait for the Enter release before it sends.
//!    `drained` reports the last such release.

use ime_core::session::Key;

/// Virtual-key codes used here (same values as Win32 `VK_*`).
pub mod vk {
    pub const BACK: u16 = 0x08;
    pub const TAB: u16 = 0x09;
    pub const RETURN: u16 = 0x0D;
    pub const SHIFT: u16 = 0x10;
    pub const CONTROL: u16 = 0x11;
    pub const MENU: u16 = 0x12;
    pub const PAUSE: u16 = 0x13;
    pub const CAPITAL: u16 = 0x14;
    pub const ESCAPE: u16 = 0x1B;
    pub const SNAPSHOT: u16 = 0x2C;
    pub const LWIN: u16 = 0x5B;
    pub const RWIN: u16 = 0x5C;
    pub const APPS: u16 = 0x5D;
    pub const F1: u16 = 0x70;
    pub const F24: u16 = 0x87;
    pub const LSHIFT: u16 = 0xA0;
    pub const RSHIFT: u16 = 0xA1;
    pub const LCONTROL: u16 = 0xA2;
    pub const RCONTROL: u16 = 0xA3;
    pub const LMENU: u16 = 0xA4;
    pub const RMENU: u16 = 0xA5;
}

pub fn is_modifier(code: u16) -> bool {
    use vk::*;
    [SHIFT, LSHIFT, RSHIFT, CONTROL, LCONTROL, RCONTROL, MENU, LMENU, RMENU, CAPITAL].contains(&code)
}

pub fn is_system(code: u16) -> bool {
    use vk::*;
    [LWIN, RWIN, APPS, SNAPSHOT, TAB].contains(&code) || (F1..=F24).contains(&code)
}

/// Modifier keys physically down at the time of the event.
#[derive(Debug, Clone, Copy, Default)]
pub struct Mods {
    pub ctrl: bool,
    pub alt: bool,
    pub win: bool,
    /// Right Alt, which is AltGr on many layouts.
    pub right_alt: bool,
    /// Shift: only read for Shift+Enter (Shift itself always passes).
    pub shift: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookEvent {
    Key(Key),
    /// Panic key: stop immediately.
    Panic,
    /// A system key (Alt+Tab, Win, F-keys, Ctrl/Alt combos...): let it through and stop.
    SystemKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Hold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    pub verdict: Verdict,
    pub event: Option<HookEvent>,
    /// The last held-back key was just released after the session stopped
    /// capturing (Enter): it is now safe to send.
    pub drained: bool,
}

impl Outcome {
    fn pass() -> Self {
        Self { verdict: Verdict::Pass, event: None, drained: false }
    }
    fn hold() -> Self {
        Self { verdict: Verdict::Hold, event: None, drained: false }
    }
    fn with(mut self, ev: HookEvent) -> Self {
        self.event = Some(ev);
        self
    }
}

#[derive(Debug, Clone)]
pub struct KeyState {
    capturing: bool,
    /// The sentence shown is complete: Enter will send it (set by the app).
    enter_sends: bool,
    /// Keys whose press reached the game and are still down.
    passed_down: [bool; 256],
    held_back: [bool; 256],
    held_before: [bool; 256],
}

impl Default for KeyState {
    fn default() -> Self {
        Self { capturing: false, enter_sends: false, passed_down: [false; 256], held_back: [false; 256], held_before: [false; 256] }
    }
}

impl KeyState {
    /// Start capturing. `is_down` reports keys physically down right now.
    pub fn begin(is_down: impl Fn(u16) -> bool) -> Self {
        let mut held_before = [false; 256];
        // Skip mouse buttons (1-6) and modifiers.
        for code in 8..=254u16 {
            held_before[usize::from(code)] = !is_modifier(code) && is_down(code);
        }
        Self { capturing: true, enter_sends: false, passed_down: [false; 256], held_back: [false; 256], held_before }
    }

    #[cfg(test)]
    pub fn capturing(&self) -> bool {
        self.capturing
    }

    /// The app resumes only after an Enter it refused, never after Esc, a
    /// system key or the panic key (the session ends then).
    #[cfg(test)]
    fn stopped_at_enter(&self) -> bool {
        !self.capturing && self.held_back[usize::from(vk::RETURN)]
    }

    /// The session committed: hold back nothing new from now on (invariant 4).
    pub fn stop(&mut self) {
        self.capturing = false;
    }

    /// Enter on the current sentence will send it (invariant 4).
    pub fn set_enter_sends(&mut self, sends: bool) {
        self.enter_sends = sends;
    }

    pub fn enter_sends(&self) -> bool {
        self.enter_sends
    }

    /// The session refused an Enter that stopped capturing: capture again.
    /// A key the game saw go down meanwhile is treated like a key held before
    /// the session (invariant 3): its repeat is held back, its release passes.
    pub fn resume(&mut self) {
        for i in 0..256 {
            if std::mem::replace(&mut self.passed_down[i], false) && !is_modifier(i as u16) {
                self.held_before[i] = true;
            }
        }
        self.capturing = true;
    }

    /// True while a key whose press was held back has not been released.
    pub fn pending_releases(&self) -> bool {
        self.held_back.iter().any(|&b| b)
    }

    /// Decide one key event. `char_of(altgr)` gives the character the key
    /// types in the target's layout (with AltGr when `altgr`), if any.
    pub fn on_key(&mut self, code: u16, up: bool, mods: Mods, char_of: impl Fn(bool) -> Option<char>) -> Outcome {
        let out = self.decide(code, up, mods, char_of);
        let i = usize::from(code & 0xFF);
        if up {
            self.passed_down[i] = false;
        } else if out.verdict == Verdict::Pass {
            self.passed_down[i] = true;
        }
        out
    }

    fn decide(&mut self, code: u16, up: bool, mods: Mods, char_of: impl Fn(bool) -> Option<char>) -> Outcome {
        let i = usize::from(code & 0xFF);
        if up {
            if std::mem::replace(&mut self.held_before[i], false) {
                return Outcome::pass();
            }
            if std::mem::replace(&mut self.held_back[i], false) {
                let mut out = Outcome::hold();
                out.drained = !self.capturing && !self.pending_releases();
                return out;
            }
            return Outcome::pass();
        }
        if !self.capturing {
            // After Enter: hold back auto-repeat of a key whose press we held back.
            return if self.held_back[i] { Outcome::hold() } else { Outcome::pass() };
        }
        if self.held_before[i] {
            return Outcome::hold();
        }
        if self.held_back[i] && (mods.ctrl || mods.alt || mods.win) {
            // Auto-repeat of a key we already hold back, now with Ctrl/Alt/Win
            // down (the player pressed Ctrl while holding a letter). Passing it
            // would give the game a press whose release we then hold back: a
            // stuck key. Found by `game_never_ends_with_a_stuck_key`.
            return Outcome::hold();
        }
        if code == vk::PAUSE {
            self.capturing = false;
            self.held_back[i] = true;
            return Outcome::hold().with(HookEvent::Panic);
        }
        if is_modifier(code) {
            return Outcome::pass();
        }
        if code == vk::BACK && mods.ctrl && !mods.alt && !mods.win {
            self.held_back[i] = true;
            return Outcome::hold().with(HookEvent::Key(Key::DeleteWord));
        }
        let altgr = if mods.right_alt && !mods.win { char_of(true) } else { None };
        if altgr.is_none() && (is_system(code) || mods.ctrl || mods.alt || mods.win) {
            self.capturing = false;
            return Outcome::pass().with(HookEvent::SystemKey);
        }
        if code == vk::ESCAPE {
            // Esc reaches the game too (it usually closes the chat box).
            self.capturing = false;
            return Outcome::pass().with(HookEvent::Key(Key::Escape));
        }
        let key = match code {
            vk::RETURN if mods.shift => Key::EnterOriginal,
            vk::RETURN => Key::Enter,
            vk::BACK => Key::Backspace,
            _ => match altgr.or_else(|| char_of(false)) {
                Some(c) => Key::Char(c),
                None => Key::Unsupported,
            },
        };
        if key == Key::EnterOriginal || (key == Key::Enter && self.enter_sends) {
            self.capturing = false;
        }
        self.held_back[i] = true;
        Outcome::hold().with(HookEvent::Key(key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: u16 = 0x41;
    const W: u16 = 0x57;
    const LEFT: u16 = 0x25;

    fn letters(code: u16) -> impl Fn(bool) -> Option<char> {
        move |altgr| if altgr { None } else { (0x41..=0x5A).contains(&code).then(|| char::from(code as u8 + 32)) }
    }

    fn key(s: &mut KeyState, code: u16, up: bool) -> Outcome {
        s.on_key(code, up, Mods::default(), letters(code))
    }

    #[test]
    fn letters_are_held_back_and_typed() {
        let mut s = KeyState::begin(|_| false);
        assert_eq!(key(&mut s, A, false), Outcome::hold().with(HookEvent::Key(Key::Char('a'))));
        assert_eq!(key(&mut s, A, true), Outcome::hold());
        assert!(!s.pending_releases());
    }

    #[test]
    fn enter_waits_for_its_release_then_reports_drained() {
        let mut s = KeyState::begin(|_| false);
        s.set_enter_sends(true);
        assert_eq!(key(&mut s, vk::RETURN, false).event, Some(HookEvent::Key(Key::Enter)));
        assert!(!s.capturing(), "Enter that sends stops capturing at once");
        assert!(s.pending_releases());
        // Auto-repeat of Enter is held back too.
        assert_eq!(key(&mut s, vk::RETURN, false).verdict, Verdict::Hold);
        // A new key after Enter goes to the game.
        assert_eq!(key(&mut s, A, false), Outcome::pass());
        let up = key(&mut s, vk::RETURN, true);
        assert_eq!(up.verdict, Verdict::Hold);
        assert!(up.drained);
    }

    #[test]
    fn shift_enter_sends_the_original_and_shift_always_passes() {
        let mut s = KeyState::begin(|_| false);
        assert_eq!(key(&mut s, vk::LSHIFT, false), Outcome::pass(), "the game sees Shift");
        let shift = Mods { shift: true, ..Mods::default() };
        let out = s.on_key(vk::RETURN, false, shift, |_| None);
        assert_eq!(out, Outcome::hold().with(HookEvent::Key(Key::EnterOriginal)));
        assert!(!s.capturing(), "Shift+Enter always sends: keys after it go to the game");
        assert_eq!(key(&mut s, vk::LSHIFT, true), Outcome::pass(), "and its release");
        let mut s = KeyState::begin(|_| false);
        let caps_a = s.on_key(A, false, shift, |_| Some('A'));
        assert_eq!(caps_a.event, Some(HookEvent::Key(Key::Char('A'))), "Shift+letter still types");
    }

    #[test]
    fn refused_enter_keeps_capturing() {
        let mut s = KeyState::begin(|_| false);
        key(&mut s, vk::RETURN, false);
        let up = key(&mut s, vk::RETURN, true);
        assert_eq!(up.verdict, Verdict::Hold, "its press was held back");
        assert!(!up.drained, "not committing");
        assert_eq!(key(&mut s, A, false).verdict, Verdict::Hold, "the next letter still goes to the session");
    }

    #[test]
    fn stale_view_is_corrected_by_the_app() {
        // The app thought the sentence was complete, the session refused Enter.
        let mut s = KeyState::begin(|_| false);
        s.set_enter_sends(true);
        key(&mut s, vk::RETURN, false);
        assert_eq!(key(&mut s, W, false), Outcome::pass(), "typed before the app caught up: reaches the game");
        s.resume();
        assert_eq!(key(&mut s, W, false), Outcome::hold(), "its auto-repeat is held back, no event");
        assert_eq!(key(&mut s, W, true), Outcome::pass(), "its release reaches the game: not stuck");
        assert_eq!(key(&mut s, A, false).verdict, Verdict::Hold, "typing goes on in the session");
        // The other way: the app thought it incomplete, the session sent it.
        let mut s = KeyState::begin(|_| false);
        key(&mut s, vk::RETURN, false);
        s.stop();
        assert_eq!(key(&mut s, A, false), Outcome::pass());
    }

    #[test]
    fn enter_released_before_the_commit_needs_no_wait() {
        let mut s = KeyState::begin(|_| false);
        key(&mut s, vk::RETURN, false);
        key(&mut s, vk::RETURN, true);
        s.stop();
        assert!(!s.pending_releases(), "the app sends at once");
    }

    #[test]
    fn keys_held_before_the_session_do_not_type() {
        let mut s = KeyState::begin(|c| c == W);
        assert_eq!(key(&mut s, W, false), Outcome::hold(), "auto-repeat, no event");
        assert_eq!(key(&mut s, W, true), Outcome::pass(), "the game gets the release");
        assert_eq!(key(&mut s, W, false).event, Some(HookEvent::Key(Key::Char('w'))), "a new press types");
    }

    #[test]
    fn modifiers_system_keys_esc_and_panic() {
        let mut s = KeyState::begin(|_| false);
        assert_eq!(key(&mut s, vk::LSHIFT, false), Outcome::pass());
        assert_eq!(key(&mut s, vk::TAB, false), Outcome::pass().with(HookEvent::SystemKey));
        let mut s = KeyState::begin(|_| false);
        assert_eq!(key(&mut s, vk::ESCAPE, false), Outcome::pass().with(HookEvent::Key(Key::Escape)));
        let mut s = KeyState::begin(|_| false);
        assert_eq!(key(&mut s, vk::PAUSE, false), Outcome::hold().with(HookEvent::Panic));
        let mut s = KeyState::begin(|_| false);
        let ctrl = Mods { ctrl: true, ..Mods::default() };
        assert_eq!(s.on_key(A, false, ctrl, letters(A)), Outcome::pass().with(HookEvent::SystemKey));
    }

    #[test]
    fn ctrl_backspace_altgr_and_unsupported() {
        let mut s = KeyState::begin(|_| false);
        let ctrl = Mods { ctrl: true, ..Mods::default() };
        assert_eq!(s.on_key(vk::BACK, false, ctrl, |_| None).event, Some(HookEvent::Key(Key::DeleteWord)));
        // AltGr is seen as Ctrl+Alt: it types when the layout gives a character.
        let altgr = Mods { ctrl: true, alt: true, right_alt: true, win: false, shift: false };
        let euro = |g: bool| g.then_some('€');
        assert_eq!(s.on_key(0x45, false, altgr, euro).event, Some(HookEvent::Key(Key::Char('€'))));
        assert_eq!(key(&mut s, LEFT, false), Outcome::hold().with(HookEvent::Key(Key::Unsupported)));
    }

    /// Simulate thousands of random, physically consistent key sequences,
    /// including keys held before the session and the hook being removed at a
    /// random moment, and check that the game never ends with a key stuck
    /// down and never misses a modifier event.
    #[test]
    fn game_never_ends_with_a_stuck_key() {
        let pool = [A, W, LEFT, vk::RETURN, vk::ESCAPE, vk::BACK, vk::TAB, vk::PAUSE, vk::LSHIFT, vk::LCONTROL, vk::LMENU, vk::RMENU];
        // (Shift is in the pool: Shift+Enter must keep every invariant too.)
        let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
        let mut next = |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % n
        };
        for _ in 0..20000 {
            let mut physical = [false; 256];
            let mut game_down = [false; 256];
            // Some keys are already down (the game saw the press).
            for &k in &pool {
                if next(6) == 0 {
                    physical[usize::from(k)] = true;
                    game_down[usize::from(k)] = true;
                }
            }
            let mut s = KeyState::begin(|c| physical[usize::from(c)]);
            let mut hooked = true;
            let mut trace = format!("start {:?}", pool.iter().filter(|&&k| physical[usize::from(k)]).collect::<Vec<_>>());
            for _ in 0..30 {
                if hooked && next(25) == 0 {
                    hooked = false; // session ended, hook removed
                }
                if hooked && next(10) == 0 {
                    s.stop(); // the session committed
                }
                if hooked && next(8) == 0 {
                    s.set_enter_sends(next(2) == 0);
                }
                if hooked && next(12) == 0 && s.stopped_at_enter() {
                    s.resume(); // Enter refused
                }
                let k = pool[next(pool.len() as u64) as usize];
                let i = usize::from(k);
                let up = physical[i] && next(2) == 0;
                physical[i] = !up;
                let right_alt = physical[usize::from(vk::RMENU)];
                let alt = right_alt || physical[usize::from(vk::LMENU)];
                // AltGr is reported as Ctrl+Alt.
                let shift = physical[usize::from(vk::LSHIFT)];
                let mods = Mods { ctrl: right_alt || physical[usize::from(vk::LCONTROL)], alt, win: false, right_alt, shift };
                let verdict = if hooked { s.on_key(k, up, mods, letters(k)).verdict } else { Verdict::Pass };
                if is_modifier(k) {
                    assert_eq!(verdict, Verdict::Pass, "modifiers always pass");
                }
                trace.push_str(&format!(" | {k:#x} {} hooked={hooked} {verdict:?}", if up { "up" } else { "down" }));
                if verdict == Verdict::Pass {
                    game_down[i] = !up;
                }
            }
            // The player lets go of everything.
            for &k in &pool {
                let i = usize::from(k);
                if physical[i] {
                    physical[i] = false;
                    let verdict = if hooked { s.on_key(k, true, Mods::default(), letters(k)).verdict } else { Verdict::Pass };
                    if verdict == Verdict::Pass {
                        game_down[i] = false;
                    }
                }
            }
            for &k in &pool {
                assert!(!game_down[usize::from(k)], "key {k:#x} left stuck down in the game: {trace}");
            }
        }
    }
}
