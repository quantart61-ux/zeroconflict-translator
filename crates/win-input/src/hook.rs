//! Low-level keyboard hook, installed ONLY while a typing session runs.
//!
//! This file is only the Win32 shell: every decision (pass or hold back, what
//! to tell the session) is made by the pure `keylogic::KeyState`, whose
//! no-stuck-key guarantees are unit tested. The callback reads key state,
//! asks `KeyState`, queues the event and posts a message. No I/O, no locks,
//! no UI, no network. It runs on the thread that installed it, so the state
//! and the queue are thread-locals drained by that thread's window procedure.
//!
//! Characters come from the target window's own keyboard layout
//! (`ToUnicodeEx` with flag 0x4, which changes no keyboard state), so numpad
//! digits, AZERTY and AltGr keys type what is printed on them.

use crate::keylogic::{HookEvent, KeyState, Mods, Verdict, vk};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetKeyState, HKL, ToUnicodeEx};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, PostMessageW, SetWindowsHookExW, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WM_APP, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

/// Tag put in `dwExtraInfo` of every event this app injects, so the hook
/// never captures its own output.
pub const MAGIC: usize = 0x5A43_4950;
/// Posted to the notify window whenever the queue has new events.
pub const WM_HOOK_EVENT: u32 = WM_APP + 1;
/// Posted once every held-back key has been released after Enter.
pub const WM_HOOK_DRAINED: u32 = WM_APP + 3;
/// Most events waiting for the message loop. Past this the loop is not
/// keeping up: stop capturing (keys go to the game again) and let the app
/// cancel the session.
pub const QUEUE_MAX: usize = 128;
static OVERFLOW: AtomicBool = AtomicBool::new(false);

static HOOK: AtomicIsize = AtomicIsize::new(0);
static NOTIFY: AtomicIsize = AtomicIsize::new(0);
/// Keyboard layout (HKL) of the target window's thread.
static LAYOUT: AtomicIsize = AtomicIsize::new(0);

thread_local! {
    static QUEUE: RefCell<VecDeque<HookEvent>> = const { RefCell::new(VecDeque::new()) };
    static STATE: RefCell<KeyState> = RefCell::new(KeyState::default());
}

pub fn is_installed() -> bool {
    HOOK.load(Ordering::SeqCst) != 0
}

fn pressed(code: u16) -> bool {
    let state = unsafe { GetAsyncKeyState(i32::from(code)) };
    state < 0
}

/// Install the hook on the calling thread (which must run a message loop).
/// `layout` is the target window's keyboard layout.
pub fn install(notify: HWND, layout: HKL) -> bool {
    if is_installed() {
        return true;
    }
    QUEUE.with(|q| {
        let mut q = q.borrow_mut();
        q.clear();
        // Allocate now, so the callback never has to grow the queue.
        q.reserve(QUEUE_MAX);
    });
    OVERFLOW.store(false, Ordering::SeqCst);
    STATE.with(|s| *s.borrow_mut() = KeyState::begin(pressed));
    NOTIFY.store(notify.0 as isize, Ordering::SeqCst);
    LAYOUT.store(layout.0 as isize, Ordering::SeqCst);
    let module = unsafe { GetModuleHandleW(None) }.ok();
    match unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), module.map(Into::into), 0) } {
        Ok(h) => {
            HOOK.store(h.0 as isize, Ordering::SeqCst);
            true
        }
        Err(_) => {
            STATE.with(|s| *s.borrow_mut() = KeyState::default());
            false
        }
    }
}

/// Remove the hook; true if one was removed. Callable from any thread: the
/// watchdog uses it when the loop that owns the hook stopped responding. Only
/// the handle is touched; the loop thread's own state is reset by `uninstall`
/// once it runs again.
pub fn force_unhook() -> bool {
    let h = HOOK.swap(0, Ordering::SeqCst);
    h != 0 && unsafe { UnhookWindowsHookEx(HHOOK(h as *mut _)) }.is_ok()
}

/// Remove the hook. Safe to call when not installed.
pub fn uninstall() {
    force_unhook();
    STATE.with(|s| *s.borrow_mut() = KeyState::default());
    QUEUE.with(|q| q.borrow_mut().clear());
}

/// Queue `ev` unless the queue is full.
fn enqueue(q: &mut VecDeque<HookEvent>, ev: HookEvent) -> bool {
    if q.len() >= QUEUE_MAX {
        return false;
    }
    q.push_back(ev);
    true
}

/// True once after the queue overflowed.
pub fn take_overflow() -> bool {
    OVERFLOW.swap(false, Ordering::SeqCst)
}

/// Next queued event, if any.
pub fn next_event() -> Option<HookEvent> {
    QUEUE.with(|q| q.borrow_mut().pop_front())
}

/// Shift is physically down right now.
pub fn shift_down() -> bool {
    pressed(vk::SHIFT)
}

/// The session committed: hold back nothing new (keylogic invariant 4).
pub fn stop_capturing() {
    STATE.with(|s| s.borrow_mut().stop());
}

/// Tell the hook whether Enter on the sentence shown will send it, so it can
/// stop holding keys back at the Enter itself (keylogic invariant 4).
pub fn set_enter_sends(sends: bool) {
    STATE.with(|s| s.borrow_mut().set_enter_sends(sends));
}

/// The session refused Enter: hold keys back again.
pub fn resume_capturing() {
    if is_installed() {
        STATE.with(|s| s.borrow_mut().resume());
    }
}

/// True while a key whose press was held back has not been released yet.
pub fn pending_keyups() -> bool {
    STATE.with(|s| s.borrow().pending_releases())
}

fn notify(msg: u32) {
    let h = NOTIFY.load(Ordering::SeqCst);
    if h != 0 {
        unsafe {
            let _ = PostMessageW(Some(HWND(h as *mut _)), msg, WPARAM(0), LPARAM(0));
        }
    }
}

/// The character a key types in the target's layout, without changing any
/// keyboard state (flag 0x4, Windows 10 1607+). None for keys that type
/// nothing, control characters and dead keys.
fn layout_char(code: u16, scan: u32, shift: bool, caps: bool, altgr: bool) -> Option<char> {
    let hkl = LAYOUT.load(Ordering::SeqCst);
    let mut state = [0u8; 256];
    if shift {
        state[usize::from(vk::SHIFT)] = 0x80;
    }
    if caps {
        state[usize::from(vk::CAPITAL)] = 0x01;
    }
    if altgr {
        for k in [vk::CONTROL, vk::LCONTROL, vk::MENU, vk::RMENU] {
            state[usize::from(k)] = 0x80;
        }
    }
    let layout = (hkl != 0).then_some(HKL(hkl as *mut _));
    let mut buf = [0u16; 4];
    let n = unsafe { ToUnicodeEx(u32::from(code), scan, &state, &mut buf, 0x4, layout) };
    if n <= 0 {
        return None;
    }
    let units = &buf[..(n as usize).min(buf.len())];
    let c = char::decode_utf16(units.iter().copied()).next()?.ok()?;
    (!c.is_control()).then_some(c)
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let pass = || unsafe { CallNextHookEx(None, code, wparam, lparam) };
    if code != HC_ACTION as i32 {
        return pass();
    }
    let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
    if info.dwExtraInfo == MAGIC {
        return pass();
    }
    let msg = wparam.0 as u32;
    let up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
    if !up && msg != WM_KEYDOWN && msg != WM_SYSKEYDOWN {
        return pass();
    }
    let key = info.vkCode as u16;
    let mods = Mods {
        ctrl: pressed(vk::CONTROL),
        alt: pressed(vk::MENU),
        win: pressed(vk::LWIN) || pressed(vk::RWIN),
        right_alt: pressed(vk::RMENU),
        shift: pressed(vk::SHIFT),
    };
    let shift = mods.shift;
    let caps = unsafe { GetKeyState(i32::from(vk::CAPITAL)) } & 1 == 1;
    let scan = info.scanCode;
    // The app's "Enter will send" flag is up to date only when it has handled
    // every queued key: this callback runs on the loop's own thread, so it
    // never runs in the middle of that work. With keys still queued (fast
    // typing) the flag may be stale, and a stale "sends" would let the keys
    // after a refused Enter reach the game. Then treat Enter as "may not
    // send": keep capturing, and the app calls `stop` if it does send.
    let fresh = QUEUE.with(|q| q.borrow().is_empty());
    let outcome = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let sends = s.enter_sends();
        if !fresh {
            s.set_enter_sends(false);
        }
        let out = s.on_key(key, up, mods, |altgr| layout_char(key, scan, shift, caps, altgr));
        s.set_enter_sends(sends);
        out
    });
    if let Some(ev) = outcome.event {
        let queued = QUEUE.with(|q| enqueue(&mut q.borrow_mut(), ev));
        if !queued {
            // Fail-open: capture nothing new. This key's press was already
            // marked held (its release stays consistent), the session is
            // cancelled, so nothing typed is ever sent.
            STATE.with(|s| s.borrow_mut().stop());
            OVERFLOW.store(true, Ordering::SeqCst);
        }
        notify(WM_HOOK_EVENT);
    }
    if outcome.drained {
        notify(WM_HOOK_DRAINED);
    }
    match outcome.verdict {
        Verdict::Pass => pass(),
        Verdict::Hold => LRESULT(1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ime_core::session::Key;

    unsafe extern "system" fn passthrough(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        unsafe { CallNextHookEx(None, code, wparam, lparam) }
    }

    /// The watchdog removes the hook from its own thread while the thread that
    /// installed it is stuck: Windows must accept that.
    #[test]
    fn hook_can_be_removed_from_another_thread() {
        let (tx, rx) = std::sync::mpsc::channel();
        let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
        let owner = std::thread::spawn(move || {
            let module = unsafe { GetModuleHandleW(None) }.ok();
            let h = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(passthrough), module.map(Into::into), 0) }.unwrap();
            tx.send(h.0 as isize).unwrap();
            // Stay alive (and "stuck": no message loop) until unhooked.
            let _ = done_rx.recv();
        });
        HOOK.store(rx.recv().unwrap(), Ordering::SeqCst);
        assert!(force_unhook());
        assert!(!is_installed());
        assert!(!force_unhook());
        done_tx.send(()).unwrap();
        owner.join().unwrap();
    }

    #[test]
    fn queue_refuses_past_its_limit() {
        let mut q = VecDeque::new();
        for _ in 0..QUEUE_MAX {
            assert!(enqueue(&mut q, HookEvent::Key(Key::Char('a'))));
        }
        assert!(!enqueue(&mut q, HookEvent::Key(Key::Char('a'))));
        assert_eq!(q.len(), QUEUE_MAX);
    }
}