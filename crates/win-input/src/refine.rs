//! AI tier link to the app (helper side, design D4).
//!
//! The helper never calls the network. When the preview has words the word
//! list does not know and the player pauses, the message loop hands the
//! Vietnamese sentence to this thread; it writes it to the app over a local
//! named pipe and posts the answer back to the message loop. The hook callback
//! never touches any of this.
//!
//! The pipe is ours: a random name chosen by the app, one instance only
//! (`FILE_FLAG_FIRST_PIPE_INSTANCE` fails if anyone else made it first), no
//! remote clients, and the one client allowed is the app that started us
//! (checked by process id). Nothing is logged or written to disk.

use ime_core::wire::{self, MAX_LINE, Reply, Request};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::io::FromRawHandle;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use windows::Win32::Foundation::{ERROR_PIPE_CONNECTED, HWND, LPARAM, WPARAM};
use windows::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeClientProcessId, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE, PIPE_WAIT,
};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows::core::PCWSTR;

/// Posted to the helper window; `lParam` owns a `Box<Reply>`.
pub const WM_REFINED: u32 = WM_APP + 4;

/// The app is connected and checked. Until then (or after the link
/// broke) nobody is asked, so the preview never waits on a dead link.
static CONNECTED: AtomicBool = AtomicBool::new(false);

pub fn connected() -> bool {
    CONNECTED.load(Ordering::Relaxed)
}

/// Shown in the preview when the link to the app is gone.
const UNAVAILABLE: &str = "không kết nối được với app";

/// Start the link thread. The message loop asks only while `connected()`;
/// of several waiting questions, only the newest is sent.
pub fn start(name: String, parent: u32, notify: HWND) -> Sender<Request> {
    let (tx, rx) = mpsc::channel();
    let notify = notify.0 as isize;
    std::thread::spawn(move || {
        let served = serve(&name, parent, notify, &rx);
        CONNECTED.store(false, Ordering::Relaxed);
        if served.is_err() {
            // Answer every later request with the reason, so the preview says why.
            while let Ok(req) = rx.recv() {
                post(notify, unavailable(&req));
            }
        }
    });
    tx
}

fn unavailable(req: &Request) -> Reply {
    Reply { session: req.session, rev: req.rev, text: None, error: Some(UNAVAILABLE.into()) }
}

/// Hand an answer to the message loop. Takes the box back if posting fails.
fn post(notify: isize, reply: Reply) {
    let ptr = Box::into_raw(Box::new(reply));
    let posted = unsafe { PostMessageW(Some(HWND(notify as *mut _)), WM_REFINED, WPARAM(0), LPARAM(ptr as isize)) };
    if posted.is_err() {
        drop(unsafe { Box::from_raw(ptr) });
    }
}

/// Take ownership of a reply posted with `WM_REFINED`.
///
/// # Safety
/// `lparam` must come from a `WM_REFINED` message posted by this module.
pub unsafe fn take(lparam: LPARAM) -> Reply {
    *unsafe { Box::from_raw(lparam.0 as *mut Reply) }
}

fn serve(name: &str, parent: u32, notify: isize, rx: &Receiver<Request>) -> Result<(), ()> {
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    let h = unsafe {
        CreateNamedPipeW(
            PCWSTR(wide.as_ptr()),
            PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            MAX_LINE as u32,
            MAX_LINE as u32,
            0,
            None,
        )
    };
    if h.is_invalid() {
        return Err(());
    }
    // The File owns the handle and closes it when this function returns.
    let file = unsafe { File::from_raw_handle(h.0 as _) };
    if let Err(e) = unsafe { ConnectNamedPipe(h, None) }
        && e.code() != ERROR_PIPE_CONNECTED.to_hresult()
    {
        return Err(());
    }
    let mut client = 0u32;
    if unsafe { GetNamedPipeClientProcessId(h, &mut client) }.is_err() || client != parent {
        return Err(());
    }
    // Questions asked before the app connected are stale now.
    while rx.try_recv().is_ok() {}
    CONNECTED.store(true, Ordering::Relaxed);
    let mut reader = BufReader::new(&file);
    let mut writer = &file;
    while let Ok(mut req) = rx.recv() {
        // The player kept typing while we waited: only the newest matters.
        while let Ok(newer) = rx.try_recv() {
            req = newer;
        }
        match ask(&mut reader, &mut writer, &req) {
            Some(reply) => post(notify, reply),
            None => {
                post(notify, unavailable(&req));
                return Err(());
            }
        }
    }
    Ok(())
}

/// One request, one answer line. `None` when the pipe broke.
fn ask(reader: &mut BufReader<&File>, writer: &mut &File, req: &Request) -> Option<Reply> {
    writer.write_all(wire::encode(req).as_bytes()).ok()?;
    let mut line = String::new();
    let n = reader.take(MAX_LINE as u64 + 1).read_line(&mut line).ok()?;
    if n == 0 {
        return None;
    }
    wire::decode::<Reply>(&line)
}
