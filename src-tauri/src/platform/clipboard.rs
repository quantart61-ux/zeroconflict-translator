//! Event-driven clipboard listener (hidden message-only window +
//! `AddClipboardFormatListener`) and plain-text clipboard writer.
//!
//! Privacy formats are checked BEFORE any text is read:
//! - `ExcludeClipboardContentFromMonitorProcessing` present -> skip
//! - `CanIncludeInClipboardHistory` == 0 or `CanUploadToCloudClipboard` == 0 -> skip

use crate::core::input_source::{
    CapturedText, InputEvent, InputOrigin, InputSink, InputSource, InputSourceError,
};
use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::DataExchange::{
    AddClipboardFormatListener, CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardOwner,
    GetClipboardSequenceNumber, IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW, RemoveClipboardFormatListener,
    SetClipboardData,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE, MSG,
    PostMessageW, PostQuitMessage, RegisterClassExW, TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_CLIPBOARDUPDATE, WM_CLOSE, WM_DESTROY, WNDCLASSEXW,
};
use windows::core::{PCWSTR, w};
use zeroize::Zeroize;

/// Never read more than this many UTF-16 units (texts > 500 chars are skipped anyway).
const MAX_READ_UNITS: usize = 2048;
const CF_HDROP: u32 = 15;

/// HWND of the listener window (0 when not running). Also used as clipboard owner
/// for our own writes, so self-generated updates are trivially recognizable.
static LISTENER_HWND: AtomicIsize = AtomicIsize::new(0);

thread_local! {
    static HANDLER: RefCell<Option<Box<dyn Fn()>>> = RefCell::new(None);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadSkip {
    Busy,
    PrivacyExcluded,
    /// Files copied in Explorer (never text to translate).
    Files,
    NotPlainText,
    TooLong,
}

impl ReadSkip {
    /// Right after another program writes, the clipboard can look empty or be
    /// held open for a few ms (found by the end-to-end test: real copies were
    /// dropped). Worth reading again shortly; files or privacy flags are final.
    fn may_settle(self) -> bool {
        matches!(self, ReadSkip::Busy | ReadSkip::NotPlainText)
    }
}

/// Reads after a write that looked empty: 3 more tries, 40 ms apart.
const SETTLE_TRIES: u32 = 3;
const SETTLE_PAUSE: Duration = Duration::from_millis(40);

/// `read_text`, read again a few times while the clipboard is still settling.
fn read_text_settled() -> Result<(String, u32), ReadSkip> {
    let mut r = read_text_seq();
    for _ in 0..SETTLE_TRIES {
        match r {
            Err(e) if e.may_settle() => {
                std::thread::sleep(SETTLE_PAUSE);
                r = read_text_seq();
            }
            _ => break,
        }
    }
    r
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteError {
    Busy,
    Failed,
}

/// Closes the clipboard when dropped.
struct ClipboardGuard;

impl Drop for ClipboardGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseClipboard();
        }
    }
}

fn open_clipboard(owner: Option<HWND>) -> Option<ClipboardGuard> {
    for _ in 0..8 {
        if unsafe { OpenClipboard(owner) }.is_ok() {
            return Some(ClipboardGuard);
        }
        std::thread::sleep(Duration::from_millis(12));
    }
    None
}

fn format_id(name: PCWSTR) -> u32 {
    unsafe { RegisterClipboardFormatW(name) }
}

fn is_available(fmt: u32) -> bool {
    fmt != 0 && unsafe { IsClipboardFormatAvailable(fmt) }.is_ok()
}

/// State of a DWORD-valued privacy format on the clipboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DwordFormat {
    Absent,
    Value(u32),
    /// Present but its value cannot be verified (no data, < 4 bytes, lock failed).
    Unreadable,
}

fn read_dword_format(fmt: u32) -> DwordFormat {
    if !is_available(fmt) {
        return DwordFormat::Absent;
    }
    unsafe {
        let Ok(h) = GetClipboardData(fmt) else { return DwordFormat::Unreadable };
        let hg = HGLOBAL(h.0);
        if GlobalSize(hg) < 4 {
            return DwordFormat::Unreadable;
        }
        let p = GlobalLock(hg) as *const u32;
        if p.is_null() {
            return DwordFormat::Unreadable;
        }
        let v = p.read_unaligned();
        let _ = GlobalUnlock(hg);
        DwordFormat::Value(v)
    }
}

/// True if the current clipboard content opted out of monitoring/history/cloud.
/// Fail-closed: a privacy format that is present but unverifiable counts as "opted out".
fn privacy_excluded() -> bool {
    if is_available(format_id(w!("ExcludeClipboardContentFromMonitorProcessing"))) {
        return true;
    }
    [w!("CanIncludeInClipboardHistory"), w!("CanUploadToCloudClipboard")]
        .into_iter()
        .any(|name| matches!(read_dword_format(format_id(name)), DwordFormat::Value(0) | DwordFormat::Unreadable))
}

/// Read plain Unicode text from the clipboard after the privacy checks.
pub fn read_text() -> Result<String, ReadSkip> {
    read_text_seq().map(|(text, _)| text)
}

/// The text and the clipboard sequence number it belongs to. The number is
/// taken while the clipboard is still open, when no other program can write:
/// taken after closing, it could already be that of a newer copy, whose
/// notification would then be skipped as "already handled".
fn read_text_seq() -> Result<(String, u32), ReadSkip> {
    let _guard = open_clipboard(None).ok_or(ReadSkip::Busy)?;
    if privacy_excluded() {
        return Err(ReadSkip::PrivacyExcluded);
    }
    let text_fmt = u32::from(CF_UNICODETEXT.0);
    if is_available(CF_HDROP) {
        return Err(ReadSkip::Files);
    }
    if !is_available(text_fmt) {
        return Err(ReadSkip::NotPlainText);
    }
    unsafe {
        let h = GetClipboardData(text_fmt).map_err(|_| ReadSkip::NotPlainText)?;
        let hg = HGLOBAL(h.0);
        let max_units = (GlobalSize(hg) / 2).min(MAX_READ_UNITS + 1);
        let p = GlobalLock(hg) as *const u16;
        if p.is_null() {
            return Err(ReadSkip::NotPlainText);
        }
        let slice = std::slice::from_raw_parts(p, max_units);
        let len = slice.iter().position(|&c| c == 0).unwrap_or(max_units);
        let result = if len > MAX_READ_UNITS {
            Err(ReadSkip::TooLong)
        } else {
            Ok((String::from_utf16_lossy(&slice[..len]), GetClipboardSequenceNumber()))
        };
        let _ = GlobalUnlock(hg);
        result
    }
}

/// Write plain text to the clipboard (owner = our listener window).
pub fn write_text(text: &str) -> Result<(), WriteError> {
    let owner = match LISTENER_HWND.load(Ordering::SeqCst) {
        0 => None,
        h => Some(HWND(h as *mut _)),
    };
    let _guard = open_clipboard(owner).ok_or(WriteError::Busy)?;
    let mut utf16: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = utf16.len() * 2;
    unsafe {
        EmptyClipboard().map_err(|_| WriteError::Failed)?;
        let hg = GlobalAlloc(GMEM_MOVEABLE, bytes).map_err(|_| WriteError::Failed)?;
        let p = GlobalLock(hg) as *mut u16;
        if p.is_null() {
            let _ = GlobalFree(Some(hg));
            return Err(WriteError::Failed);
        }
        std::ptr::copy_nonoverlapping(utf16.as_ptr(), p, utf16.len());
        let _ = GlobalUnlock(hg);
        utf16.zeroize();
        if SetClipboardData(u32::from(CF_UNICODETEXT.0), Some(HANDLE(hg.0))).is_err() {
            let _ = GlobalFree(Some(hg));
            return Err(WriteError::Failed);
        }
    }
    Ok(())
}

/// True when the current clipboard owner is our own listener window.
fn owned_by_us() -> bool {
    let ours = LISTENER_HWND.load(Ordering::SeqCst);
    ours != 0 && unsafe { GetClipboardOwner() }.map(|h| h.0 as isize == ours).unwrap_or(false)
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CLIPBOARDUPDATE => {
            HANDLER.with(|h| {
                if let Some(f) = h.borrow().as_ref() {
                    f();
                }
            });
            LRESULT(0)
        }
        WM_CLOSE => {
            unsafe {
                let _ = RemoveClipboardFormatListener(hwnd);
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// v1 input source: OS clipboard-update events (no polling, no key hooks).
pub struct ClipboardInputSource {
    paused: Arc<AtomicBool>,
    running: bool,
}

impl ClipboardInputSource {
    /// `paused` is checked before the clipboard is even opened.
    pub fn new(paused: Arc<AtomicBool>) -> Self {
        Self { paused, running: false }
    }
}

impl InputSource for ClipboardInputSource {
    fn origin(&self) -> InputOrigin {
        InputOrigin::Clipboard
    }

    fn start(&mut self, sink: InputSink) -> Result<(), InputSourceError> {
        if self.running || LISTENER_HWND.load(Ordering::SeqCst) != 0 {
            return Err(InputSourceError::AlreadyRunning);
        }
        let paused = self.paused.clone();
        let (tx, rx) = std::sync::mpsc::channel::<Result<(), &'static str>>();
        std::thread::Builder::new()
            .name("clipboard-listener".into())
            .spawn(move || unsafe {
                let hinstance = match GetModuleHandleW(None) {
                    Ok(h) => h,
                    Err(_) => {
                        let _ = tx.send(Err("module_handle"));
                        return;
                    }
                };
                let class_name = w!("ZeroConflictClipboardListener");
                let wc = WNDCLASSEXW {
                    cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(wnd_proc),
                    hInstance: hinstance.into(),
                    lpszClassName: class_name,
                    ..Default::default()
                };
                RegisterClassExW(&wc);
                let hwnd = match CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    class_name,
                    w!("ZeroConflict clipboard"),
                    WINDOW_STYLE(0),
                    0,
                    0,
                    0,
                    0,
                    Some(HWND_MESSAGE),
                    None,
                    Some(hinstance.into()),
                    None,
                ) {
                    Ok(h) => h,
                    Err(_) => {
                        let _ = tx.send(Err("create_window"));
                        return;
                    }
                };
                // Last clipboard sequence number handled. WM_CLIPBOARDUPDATE carries no
                // snapshot: several queued notifications may all see the same (latest)
                // content, which must count as ONE update (never as a double copy).
                let last_seq = Cell::new(0u32);
                HANDLER.with(|h| {
                    *h.borrow_mut() = Some(Box::new(move || {
                        if paused.load(Ordering::SeqCst) {
                            return;
                        }
                        let seq = GetClipboardSequenceNumber();
                        if seq != 0 && seq == last_seq.get() {
                            return;
                        }
                        last_seq.set(seq);
                        let now = Instant::now();
                        if owned_by_us() {
                            sink(InputEvent::Skipped { at: now });
                            return;
                        }
                        let read = read_text_settled();
                        // The text read is the clipboard as it is now. A writer that
                        // publishes twice (OleSetClipboard then OleFlushClipboard) may
                        // have written again while we waited for it to settle: that
                        // queued notification is the same copy, not a second one
                        // (it was translated twice, or looked like a double copy).
                        // Only after a successful read: if the read failed, the next
                        // notification must still get its chance.
                        if let Ok((_, seq)) = &read
                            && *seq != 0
                        {
                            last_seq.set(*seq);
                        }
                        match read {
                            Ok((text, _)) => sink(InputEvent::Captured(CapturedText {
                                origin: InputOrigin::Clipboard,
                                text,
                                captured_at: now,
                            })),
                            Err(_) => sink(InputEvent::Skipped { at: now }),
                        }
                    }));
                });
                if AddClipboardFormatListener(hwnd).is_err() {
                    let _ = DestroyWindow(hwnd);
                    let _ = tx.send(Err("add_listener"));
                    return;
                }
                LISTENER_HWND.store(hwnd.0 as isize, Ordering::SeqCst);
                let _ = tx.send(Ok(()));

                let mut msg = MSG::default();
                // GetMessageW returns -1 on error: `as_bool()` would treat it as true
                // and spin forever. Only a strictly positive result is a message.
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                HANDLER.with(|h| *h.borrow_mut() = None);
                LISTENER_HWND.store(0, Ordering::SeqCst);
            })
            .map_err(|_| InputSourceError::Platform("spawn"))?;

        match rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(())) => {
                self.running = true;
                Ok(())
            }
            Ok(Err(e)) => Err(InputSourceError::Platform(e)),
            Err(_) => Err(InputSourceError::Platform("start_timeout")),
        }
    }

    fn stop(&mut self) {
        let h = LISTENER_HWND.load(Ordering::SeqCst);
        if h != 0 {
            unsafe {
                let _ = PostMessageW(Some(HWND(h as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        self.running = false;
    }
}

impl Drop for ClipboardInputSource {
    fn drop(&mut self) {
        self.stop();
    }
}
