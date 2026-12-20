//! Low-level keyboard hook, installed ONLY while a typing session runs.
//!
//! The callback is kept tiny: it reads an atomic flag, handles the panic key,
//! queues the event and posts a message. No I/O, no locks, no UI, no network.
//! It runs on the main thread (the thread that installed it), so the queue is a
//! thread-local and is drained by the main window procedure.
//!
//! Three details keep the game from seeing half a key press:
//! - a key whose press was held back also has its release held back, even
//!   after Enter: the app waits for that release before it sends anything
//!   (`pending_keyups`, `WM_HOOK_DRAINED`);
//! - keys already held when the session starts (a movement key) are ignored
//!   while they auto-repeat, and their release still reaches the game;
//! - characters come from the target window's own keyboard layout
//!   (`ToUnicodeEx` without touching keyboard state), so numpad digits,
//!   AZERTY and AltGr keys type what is printed on them.

use crate::session::Key;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, HKL, ToUnicodeEx, VIRTUAL_KEY, VK_APPS, VK_BACK, VK_CAPITAL, VK_CONTROL, VK_ESCAPE, VK_F1,
    VK_F24, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU, VK_OEM_1, VK_OEM_2, VK_OEM_7, VK_OEM_COMMA,
    VK_OEM_MINUS, VK_OEM_PERIOD, VK_PAUSE, VK_RCONTROL, VK_RETURN, VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT,
    VK_SNAPSHOT, VK_SPACE, VK_TAB,
};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookEvent {
    Key(Key),
    /// Panic key: stop immediately.
    Panic,
    /// A system key (Alt+Tab, Win, F-keys, Ctrl/Alt combos...): let it through and stop.
    SystemKey,
}

static ACTIVE: AtomicBool = AtomicBool::new(false);
static HOOK: AtomicIsize = AtomicIsize::new(0);
static NOTIFY: AtomicIsize = AtomicIsize::new(0);
/// Keyboard layout (HKL) of the target window's thread.
static LAYOUT: AtomicIsize = AtomicIsize::new(0);

thread_local! {
    static QUEUE: RefCell<VecDeque<HookEvent>> = const { RefCell::new(VecDeque::new()) };
    /// Keys whose key-down was swallowed, so their key-up is swallowed too.
    static SWALLOWED: RefCell<[bool; 256]> = const { RefCell::new([false; 256]) };
    /// Keys already down when the session started.
    static HELD: RefCell<[bool; 256]> = const { RefCell::new([false; 256]) };
}

pub fn is_installed() -> bool {
    HOOK.load(Ordering::SeqCst) != 0
}

/// Install the hook on the calling thread (which must run a message loop).
/// `layout` is the target window's keyboard layout.
pub fn install(notify: HWND, layout: HKL) -> bool {
    if is_installed() {
        return true;
    }
    QUEUE.with(|q| q.borrow_mut().clear());
    SWALLOWED.with(|s| *s.borrow_mut() = [false; 256]);
    HELD.with(|h| {
        let mut held = [false; 256];
        // Skip mouse buttons (1-6) and modifiers.
        for vk in 8..=254u16 {
            held[usize::from(vk)] = !is_modifier(VIRTUAL_KEY(vk)) && pressed(VIRTUAL_KEY(vk));
        }
        *h.borrow_mut() = held;
    });
    NOTIFY.store(notify.0 as isize, Ordering::SeqCst);
    LAYOUT.store(layout.0 as isize, Ordering::SeqCst);
    let module = unsafe { GetModuleHandleW(None) }.ok();
    match unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), module.map(Into::into), 0) } {
        Ok(h) => {
            HOOK.store(h.0 as isize, Ordering::SeqCst);
            ACTIVE.store(true, Ordering::SeqCst);
            true
        }
        Err(_) => false,
    }
}

/// Remove the hook. Safe to call when not installed.
pub fn uninstall() {
    ACTIVE.store(false, Ordering::SeqCst);
    let h = HOOK.swap(0, Ordering::SeqCst);
    if h != 0 {
        unsafe {
            let _ = UnhookWindowsHookEx(HHOOK(h as *mut _));
        }
    }
    QUEUE.with(|q| q.borrow_mut().clear());
}

/// Next queued event, if any.
pub fn next_event() -> Option<HookEvent> {
    QUEUE.with(|q| q.borrow_mut().pop_front())
}

/// True while a key whose press was held back has not been released yet.
pub fn pending_keyups() -> bool {
    SWALLOWED.with(|s| s.borrow().iter().any(|&b| b))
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
fn layout_char(vk: VIRTUAL_KEY, scan: u32, shift: bool, caps: bool, altgr: bool) -> Option<char> {
    let hkl = LAYOUT.load(Ordering::SeqCst);
    if hkl == 0 {
        return if altgr { None } else { to_char(vk, shift, caps) };
    }
    let mut state = [0u8; 256];
    if shift {
        state[usize::from(VK_SHIFT.0)] = 0x80;
    }
    if caps {
        state[usize::from(VK_CAPITAL.0)] = 0x01;
    }
    if altgr {
        for k in [VK_CONTROL, VK_LCONTROL, VK_MENU, VK_RMENU] {
            state[usize::from(k.0)] = 0x80;
        }
    }
    let mut buf = [0u16; 4];
    let n = unsafe { ToUnicodeEx(u32::from(vk.0), scan, &state, &mut buf, 0x4, Some(HKL(hkl as *mut _))) };
    if n <= 0 {
        return None;
    }
    let units = &buf[..(n as usize).min(buf.len())];
    let c = char::decode_utf16(units.iter().copied()).next()?.ok()?;
    (!c.is_control()).then_some(c)
}

fn pressed(vk: VIRTUAL_KEY) -> bool {
    let state = unsafe { GetAsyncKeyState(i32::from(vk.0)) };
    state < 0
}

fn is_modifier(vk: VIRTUAL_KEY) -> bool {
    [VK_SHIFT, VK_LSHIFT, VK_RSHIFT, VK_CONTROL, VK_LCONTROL, VK_RCONTROL, VK_MENU, VK_LMENU, VK_RMENU, VK_CAPITAL]
        .contains(&vk)
}

fn is_system(vk: VIRTUAL_KEY) -> bool {
    [VK_LWIN, VK_RWIN, VK_APPS, VK_SNAPSHOT, VK_TAB].contains(&vk) || (VK_F1.0..=VK_F24.0).contains(&vk.0)
}

/// Map a key to a typed character (US layout, ASCII only in the PoC).
fn to_char(vk: VIRTUAL_KEY, shift: bool, caps: bool) -> Option<char> {
    let v = vk.0;
    if (u16::from(b'A')..=u16::from(b'Z')).contains(&v) {
        let c = char::from(v as u8);
        return Some(if shift ^ caps { c } else { c.to_ascii_lowercase() });
    }
    if (u16::from(b'0')..=u16::from(b'9')).contains(&v) {
        let d = (v - u16::from(b'0')) as usize;
        return Some(if shift { [')', '!', '@', '#', '$', '%', '^', '&', '*', '('][d] } else { char::from(v as u8) });
    }
    let pair = match vk {
        VK_SPACE => (' ', ' '),
        VK_OEM_COMMA => (',', '<'),
        VK_OEM_PERIOD => ('.', '>'),
        VK_OEM_2 => ('/', '?'),
        VK_OEM_1 => (';', ':'),
        VK_OEM_7 => ('\'', '"'),
        VK_OEM_MINUS => ('-', '_'),
        _ => return None,
    };
    Some(if shift { pair.1 } else { pair.0 })
}

fn push(ev: HookEvent) {
    QUEUE.with(|q| q.borrow_mut().push_back(ev));
    notify(WM_HOOK_EVENT);
}

fn idx(vk: u32) -> usize {
    (vk & 0xFF) as usize
}

fn mark_swallowed(vk: u32) {
    SWALLOWED.with(|s| s.borrow_mut()[idx(vk)] = true);
}

fn is_swallowed(vk: u32) -> bool {
    SWALLOWED.with(|s| s.borrow()[idx(vk)])
}

fn take_swallowed(vk: u32) -> bool {
    SWALLOWED.with(|s| std::mem::replace(&mut s.borrow_mut()[idx(vk)], false))
}

fn take_held(vk: u32) -> bool {
    HELD.with(|h| std::mem::replace(&mut h.borrow_mut()[idx(vk)], false))
}

fn is_held(vk: u32) -> bool {
    HELD.with(|h| h.borrow()[idx(vk)])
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
    let vk_code = info.vkCode;
    let vk = VIRTUAL_KEY(vk_code as u16);
    let active = ACTIVE.load(Ordering::SeqCst);

    if msg == WM_KEYUP || msg == WM_SYSKEYUP {
        if take_held(vk_code) {
            // Held before the session: the game saw the press, so it gets the release.
            return pass();
        }
        if take_swallowed(vk_code) {
            if !active && !pending_keyups() {
                notify(WM_HOOK_DRAINED);
            }
            return LRESULT(1);
        }
        return pass();
    }
    if msg != WM_KEYDOWN && msg != WM_SYSKEYDOWN {
        return pass();
    }
    if !active {
        // After Enter: hold back auto-repeat of a key whose press we held back.
        return if is_swallowed(vk_code) { LRESULT(1) } else { pass() };
    }
    if is_held(vk_code) {
        // Auto-repeat of a key held since before the session: not typing.
        return LRESULT(1);
    }

    if vk == VK_PAUSE {
        // Panic: stop swallowing right now, before the main loop even runs.
        ACTIVE.store(false, Ordering::SeqCst);
        mark_swallowed(vk_code);
        push(HookEvent::Panic);
        return LRESULT(1);
    }
    if is_modifier(vk) {
        return pass();
    }
    let win = pressed(VK_LWIN) || pressed(VK_RWIN);
    let shift = pressed(VK_SHIFT);
    let caps = unsafe { GetKeyState(i32::from(VK_CAPITAL.0)) } & 1 == 1;
    let scan = info.scanCode;
    if vk == VK_BACK && pressed(VK_CONTROL) && !pressed(VK_MENU) && !win {
        // Ctrl+Backspace edits the sentence instead of ending the session.
        push(HookEvent::Key(Key::DeleteWord));
        mark_swallowed(vk_code);
        return LRESULT(1);
    }
    // AltGr (right Alt, seen as Ctrl+Alt) types characters on many layouts.
    let altgr = if pressed(VK_RMENU) && !win { layout_char(vk, scan, shift, caps, true) } else { None };
    if altgr.is_none() && (is_system(vk) || pressed(VK_CONTROL) || pressed(VK_MENU) || win) {
        ACTIVE.store(false, Ordering::SeqCst);
        push(HookEvent::SystemKey);
        return pass();
    }
    if vk == VK_ESCAPE {
        // Let Esc reach the game too (it usually closes the chat box).
        ACTIVE.store(false, Ordering::SeqCst);
        push(HookEvent::Key(Key::Escape));
        return pass();
    }

    let key = match vk {
        VK_RETURN => Key::Enter,
        VK_BACK => Key::Backspace,
        _ => match altgr.or_else(|| layout_char(vk, scan, shift, caps, false)) {
            Some(c) => Key::Char(c),
            // Arrows, Delete, dead keys...: held back, and the preview says so.
            None => Key::Unsupported,
        },
    };
    if key == Key::Enter {
        // Nothing new may be swallowed; only this Enter's release is awaited.
        ACTIVE.store(false, Ordering::SeqCst);
    }
    push(HookEvent::Key(key));
    mark_swallowed(vk_code);
    LRESULT(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_follow_shift_and_caps() {
        let a = VIRTUAL_KEY(u16::from(b'A'));
        assert_eq!(to_char(a, false, false), Some('a'));
        assert_eq!(to_char(a, true, false), Some('A'));
        assert_eq!(to_char(a, false, true), Some('A'));
        assert_eq!(to_char(a, true, true), Some('a'));
    }

    #[test]
    fn digits_and_punctuation() {
        assert_eq!(to_char(VIRTUAL_KEY(u16::from(b'1')), false, false), Some('1'));
        assert_eq!(to_char(VIRTUAL_KEY(u16::from(b'1')), true, false), Some('!'));
        assert_eq!(to_char(VK_SPACE, false, false), Some(' '));
        assert_eq!(to_char(VK_OEM_COMMA, false, false), Some(','));
        assert_eq!(to_char(VK_OEM_2, true, false), Some('?'));
        assert_eq!(to_char(VK_F1, false, false), None);
    }

    #[test]
    fn system_and_modifier_keys() {
        assert!(is_system(VK_TAB));
        assert!(is_system(VK_LWIN));
        assert!(is_system(VK_F1));
        assert!(is_system(VK_F24));
        assert!(!is_system(VK_RETURN));
        assert!(is_modifier(VK_LSHIFT));
        assert!(!is_modifier(VK_SPACE));
    }
}
