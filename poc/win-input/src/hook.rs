//! Low-level keyboard hook, installed ONLY while a typing session runs.
//!
//! The callback is kept tiny: it reads an atomic flag, handles the panic key,
//! queues the event and posts a message. No I/O, no locks, no UI, no network.
//! It runs on the main thread (the thread that installed it), so the queue is a
//! thread-local and is drained by the main window procedure.

use crate::session::Key;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, VIRTUAL_KEY, VK_APPS, VK_BACK, VK_CAPITAL, VK_CONTROL, VK_ESCAPE, VK_F1,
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

thread_local! {
    static QUEUE: RefCell<VecDeque<HookEvent>> = const { RefCell::new(VecDeque::new()) };
    /// Keys whose key-down was swallowed, so their key-up is swallowed too.
    static SWALLOWED: RefCell<[bool; 256]> = const { RefCell::new([false; 256]) };
}

pub fn is_installed() -> bool {
    HOOK.load(Ordering::SeqCst) != 0
}

/// Install the hook on the calling thread (which must run a message loop).
pub fn install(notify: HWND) -> bool {
    if is_installed() {
        return true;
    }
    QUEUE.with(|q| q.borrow_mut().clear());
    SWALLOWED.with(|s| *s.borrow_mut() = [false; 256]);
    NOTIFY.store(notify.0 as isize, Ordering::SeqCst);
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
    let h = NOTIFY.load(Ordering::SeqCst);
    if h != 0 {
        unsafe {
            let _ = PostMessageW(Some(HWND(h as *mut _)), WM_HOOK_EVENT, WPARAM(0), LPARAM(0));
        }
    }
}

fn mark_swallowed(vk: u32) {
    SWALLOWED.with(|s| s.borrow_mut()[(vk & 0xFF) as usize] = true);
}

fn take_swallowed(vk: u32) -> bool {
    SWALLOWED.with(|s| std::mem::replace(&mut s.borrow_mut()[(vk & 0xFF) as usize], false))
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let pass = || unsafe { CallNextHookEx(None, code, wparam, lparam) };
    if code != HC_ACTION as i32 || !ACTIVE.load(Ordering::SeqCst) {
        return pass();
    }
    let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
    if info.dwExtraInfo == MAGIC {
        return pass();
    }
    let msg = wparam.0 as u32;
    let vk_code = info.vkCode;
    let vk = VIRTUAL_KEY(vk_code as u16);

    if msg == WM_KEYUP || msg == WM_SYSKEYUP {
        return if take_swallowed(vk_code) { LRESULT(1) } else { pass() };
    }
    if msg != WM_KEYDOWN && msg != WM_SYSKEYDOWN {
        return pass();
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
    if is_system(vk) || pressed(VK_CONTROL) || pressed(VK_MENU) || pressed(VK_LWIN) || pressed(VK_RWIN) {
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
        VK_RETURN => Some(Key::Enter),
        VK_BACK => Some(Key::Backspace),
        _ => {
            let caps = unsafe { GetKeyState(i32::from(VK_CAPITAL.0)) } & 1 == 1;
            to_char(vk, pressed(VK_SHIFT), caps).map(Key::Char)
        }
    };
    if let Some(k) = key {
        if k == Key::Enter {
            // Nothing more may be swallowed until the session is restarted.
            ACTIVE.store(false, Ordering::SeqCst);
        }
        push(HookEvent::Key(k));
    }
    // Every other key is held back while composing (arrows, Delete...).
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
