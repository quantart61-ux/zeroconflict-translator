//! Three ways to put the committed sentence into the focused text box, so the
//! PoC can find out which one a given app or game accepts. Each runs once per
//! Enter and is never retried (a retry could send the message twice).

use crate::hook::MAGIC;
use ime_core::session::utf16_chunks;
use std::time::Duration;
use zeroize::Zeroizing;
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND, LPARAM, WPARAM};
use windows::Win32::System::DataExchange::{
    CloseClipboard, CountClipboardFormats, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber,
    IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC,
    MapVirtualKeyW, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_RETURN, VK_V,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GUITHREADINFO, GetGUIThreadInfo, GetWindowThreadProcessId, PostMessageW, WM_CHAR, WM_KEYDOWN, WM_KEYUP,
};
use windows::core::w;

/// UTF-16 units per SendInput batch.
const BATCH_UNITS: usize = 32;
const BATCH_PAUSE: Duration = Duration::from_millis(4);
/// Pause after the text so the box has it all before Enter arrives.
const BEFORE_ENTER: Duration = Duration::from_millis(25);
/// How long the pasted text stays on the clipboard before the old one is put back.
const CLIPBOARD_HOLD: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Unicode,
    Clipboard,
    WmChar,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Mode::Unicode => "1 · SendInput Unicode",
            Mode::Clipboard => "2 · Dán clipboard",
            Mode::WmChar => "3 · WM_CHAR",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    pub ok: bool,
    pub units: usize,
    pub detail: &'static str,
}

impl Outcome {
    fn ok(units: usize) -> Self {
        Self { ok: true, units, detail: "ok" }
    }
    fn fail(units: usize, detail: &'static str) -> Self {
        Self { ok: false, units, detail }
    }
}

/// Send `text` then Enter to `target` (the window that was in front when the
/// session started) using `mode`.
pub fn send(mode: Mode, text: &str, target: HWND) -> Outcome {
    match mode {
        Mode::Unicode => send_unicode(text),
        Mode::Clipboard => send_clipboard(text),
        Mode::WmChar => send_wm_char(text, target),
    }
}

fn key_input(vk: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: MAGIC },
        },
    }
}

fn inject(inputs: &[INPUT]) -> bool {
    let sent = unsafe { SendInput(inputs, std::mem::size_of::<INPUT>() as i32) };
    sent as usize == inputs.len()
}

/// A real key press or release, with its scan code: games built on SDL,
/// raw input or DirectInput read the scan code and ignore a key without one
/// (DDNet ignored our Enter until this was added).
fn vk_input(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    let scan = unsafe { MapVirtualKeyW(u32::from(vk.0), MAPVK_VK_TO_VSC) } as u16;
    key_input(vk, scan, if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) })
}

fn press(vk: VIRTUAL_KEY) -> bool {
    inject(&[vk_input(vk, false), vk_input(vk, true)])
}

fn send_unicode(text: &str) -> Outcome {
    let mut units = 0;
    for chunk in utf16_chunks(text, BATCH_UNITS) {
        let inputs: Vec<INPUT> = chunk
            .iter()
            .flat_map(|&u| {
                [key_input(VIRTUAL_KEY(0), u, KEYEVENTF_UNICODE), key_input(VIRTUAL_KEY(0), u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)]
            })
            .collect();
        if !inject(&inputs) {
            return Outcome::fail(units, "sendinput_blocked");
        }
        units += chunk.len();
        std::thread::sleep(BATCH_PAUSE);
    }
    std::thread::sleep(BEFORE_ENTER);
    if !press(VK_RETURN) {
        return Outcome::fail(units, "enter_blocked");
    }
    Outcome::ok(units)
}

// ---------- clipboard ----------

struct ClipboardGuard;

impl Drop for ClipboardGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseClipboard();
        }
    }
}

/// Opened without an owner window: a window of ours as owner would make
/// other programs wait on our thread (WM_DESTROYCLIPBOARD) when they copy.
fn open_clipboard() -> Option<ClipboardGuard> {
    for _ in 0..8 {
        if unsafe { OpenClipboard(None) }.is_ok() {
            return Some(ClipboardGuard);
        }
        std::thread::sleep(Duration::from_millis(12));
    }
    None
}

/// What was on the clipboard before we used it.
enum Saved {
    Empty,
    /// Wiped from memory when dropped: it is the user's own clipboard.
    Text(Zeroizing<String>),
}

/// Read the current clipboard. `None` means it holds something other than
/// plain text (an image, files...) that we could not put back, so we refuse.
fn save_clipboard() -> Option<Saved> {
    let _g = open_clipboard()?;
    let text_fmt = u32::from(CF_UNICODETEXT.0);
    unsafe {
        if CountClipboardFormats() == 0 {
            return Some(Saved::Empty);
        }
        if IsClipboardFormatAvailable(text_fmt).is_err() {
            return None;
        }
        let h = GetClipboardData(text_fmt).ok()?;
        let hg = HGLOBAL(h.0);
        let max = GlobalSize(hg) / 2;
        let p = GlobalLock(hg) as *const u16;
        if p.is_null() {
            return None;
        }
        let slice = std::slice::from_raw_parts(p, max);
        let len = slice.iter().position(|&c| c == 0).unwrap_or(max);
        let s = String::from_utf16_lossy(&slice[..len]);
        let _ = GlobalUnlock(hg);
        Some(Saved::Text(Zeroizing::new(s)))
    }
}

fn alloc_global(bytes: &[u8]) -> Option<HGLOBAL> {
    unsafe {
        let hg = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)).ok()?;
        let p = GlobalLock(hg) as *mut u8;
        if p.is_null() {
            let _ = GlobalFree(Some(hg));
            return None;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
        let _ = GlobalUnlock(hg);
        Some(hg)
    }
}

fn set_data(fmt: u32, bytes: &[u8]) -> bool {
    let Some(hg) = alloc_global(bytes) else { return false };
    if unsafe { SetClipboardData(fmt, Some(HANDLE(hg.0))) }.is_err() {
        unsafe {
            let _ = GlobalFree(Some(hg));
        }
        return false;
    }
    true
}

/// Put `text` (or nothing) on the clipboard, marked so that clipboard
/// history, cloud sync and clipboard watchers (including our v1 app) skip it.
/// With `only_if_seq`, write only if the clipboard is still at that sequence
/// number: checked while we hold it open, so nobody can write in between.
fn write_clipboard(text: Option<&str>, only_if_seq: Option<u32>) -> bool {
    let Some(_g) = open_clipboard() else { return false };
    unsafe {
        if only_if_seq.is_some_and(|s| GetClipboardSequenceNumber() != s) {
            return false;
        }
        if EmptyClipboard().is_err() {
            return false;
        }
        let zero = 0u32.to_ne_bytes();
        let _ = set_data(RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")), &zero);
        let _ = set_data(RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory")), &zero);
        let _ = set_data(RegisterClipboardFormatW(w!("CanUploadToCloudClipboard")), &zero);
        match text {
            None => true,
            Some(t) => {
                let bytes: Zeroizing<Vec<u8>> = Zeroizing::new(t.encode_utf16().chain(std::iter::once(0)).flat_map(u16::to_ne_bytes).collect());
                set_data(u32::from(CF_UNICODETEXT.0), &bytes)
            }
        }
    }
}

fn send_clipboard(text: &str) -> Outcome {
    let units = text.encode_utf16().count();
    let Some(saved) = save_clipboard() else {
        return Outcome::fail(0, "clipboard_holds_non_text");
    };
    if !write_clipboard(Some(text), None) {
        return Outcome::fail(0, "clipboard_busy");
    }
    // Read right after our write. Windows changes the number when we close
    // the clipboard, so it cannot be read earlier; a write by someone else in
    // the few microseconds between the two calls is not detected (accepted:
    // a person cannot copy that fast, and programs that react to our write
    // get the change notice only after this). Any later write is caught.
    let our_seq = unsafe { GetClipboardSequenceNumber() };
    let pasted = inject(&[
        vk_input(VK_CONTROL, false),
        vk_input(VK_V, false),
        vk_input(VK_V, true),
        vk_input(VK_CONTROL, true),
    ]);
    if !pasted {
        // Windows took only part of it: release both keys anyway (an extra
        // release is harmless, a missing one leaves Ctrl stuck down).
        let _ = inject(&[vk_input(VK_V, true), vk_input(VK_CONTROL, true)]);
    }
    std::thread::sleep(Duration::from_millis(60));
    // Someone else wrote the clipboard before the target read it: the box
    // may hold their text (say, a password just copied), so never press Enter.
    if pasted && unsafe { GetClipboardSequenceNumber() } != our_seq {
        return Outcome::fail(units, "clipboard_changed_before_enter");
    }
    let entered = pasted && press(VK_RETURN);
    std::thread::sleep(CLIPBOARD_HOLD);
    // Put the old clipboard back only if nobody wrote to it meanwhile.
    let restored = match &saved {
        Saved::Empty => write_clipboard(None, Some(our_seq)),
        Saved::Text(t) => write_clipboard(Some(t), Some(our_seq)),
    };
    match (pasted, entered, restored) {
        (false, _, _) => Outcome::fail(0, "paste_blocked"),
        (true, false, _) => Outcome::fail(units, "enter_blocked"),
        (true, true, false) => Outcome { ok: true, units, detail: "ok_clipboard_not_restored" },
        (true, true, true) => Outcome::ok(units),
    }
}

// ---------- WM_CHAR ----------

/// The control that has keyboard focus inside `top` (child edit boxes), or `top`.
fn focus_target(top: HWND) -> HWND {
    let thread = unsafe { GetWindowThreadProcessId(top, None) };
    let mut info = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    if thread != 0 && unsafe { GetGUIThreadInfo(thread, &mut info) }.is_ok() && !info.hwndFocus.is_invalid() {
        info.hwndFocus
    } else {
        top
    }
}

fn send_wm_char(text: &str, top: HWND) -> Outcome {
    let target = focus_target(top);
    let mut units = 0;
    for u in text.encode_utf16() {
        if unsafe { PostMessageW(Some(target), WM_CHAR, WPARAM(usize::from(u)), LPARAM(1)) }.is_err() {
            return Outcome::fail(units, "postmessage_failed");
        }
        units += 1;
    }
    std::thread::sleep(BEFORE_ENTER);
    // Enter as key down/up (many boxes ignore a bare WM_CHAR '\r').
    let scan: isize = 0x1C << 16;
    let down = LPARAM(1 | scan);
    let up = LPARAM(1 | scan | (1 << 30) | (1 << 31));
    let vk = WPARAM(usize::from(VK_RETURN.0));
    let ok = unsafe { PostMessageW(Some(target), WM_KEYDOWN, vk, down).is_ok() && PostMessageW(Some(target), WM_KEYUP, vk, up).is_ok() };
    if ok { Outcome::ok(units) } else { Outcome::fail(units, "enter_post_failed") }
}
