//! Watchdog: while the keyboard hook is installed, a separate thread checks
//! that the message loop (which also runs the hook callback) is still alive.
//!
//! - Loop silent for `STALL` (300 ms): remove the hook from this thread (the
//!   keyboard is back at once) and post `WM_WATCHDOG`, so the session is
//!   cancelled as soon as the loop runs again.
//! - Loop still silent at `DEAD` (800 ms): exit the process. Windows removes the
//!   hook of a dead process, so the keyboard comes back for sure; nothing is
//!   sent, no Enter, no partial text (fail-open).
//!
//! The loop proves it is alive with `beat()`: after every message, and on a
//! 100 ms timer while the hook is installed (`GetMessageW` sleeps otherwise).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

pub const WM_WATCHDOG: u32 = WM_APP + 5;
/// How often the loop beats while the hook is installed.
pub const BEAT_MS: u32 = 100;
const STALL: Duration = Duration::from_millis(300);
const DEAD: Duration = Duration::from_millis(800);
const CHECK: Duration = Duration::from_millis(50);

static START: OnceLock<Instant> = OnceLock::new();
/// Milliseconds since START of the last beat.
static BEAT: AtomicU64 = AtomicU64::new(0);
static STALL_SENT: AtomicBool = AtomicBool::new(false);
static NOTIFY: AtomicIsize = AtomicIsize::new(0);

fn now_ms() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// The loop is alive.
pub fn beat() {
    BEAT.store(now_ms(), Ordering::SeqCst);
}

/// The stall notice was handled (the session is cancelled).
pub fn stall_handled() {
    STALL_SENT.store(false, Ordering::SeqCst);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Nothing,
    /// Cancel the session when the loop runs again.
    Cancel,
    /// Exit the process now.
    Exit,
}

/// Pure decision, unit tested.
pub fn decide(hooked: bool, silent: Duration, stall_sent: bool) -> Action {
    if !hooked {
        Action::Nothing
    } else if silent >= DEAD {
        Action::Exit
    } else if silent >= STALL && !stall_sent {
        Action::Cancel
    } else {
        Action::Nothing
    }
}

/// Start the watchdog thread. `exit_code` is used when it ends the process.
pub fn start(notify: HWND, is_hooked: fn() -> bool, unhook: fn() -> bool, exit_code: i32) {
    NOTIFY.store(notify.0 as isize, Ordering::SeqCst);
    beat();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(CHECK);
            let silent = Duration::from_millis(now_ms().saturating_sub(BEAT.load(Ordering::SeqCst)));
            let stall_sent = STALL_SENT.load(Ordering::SeqCst);
            // After the early unhook the hook is gone, but a loop that never
            // answers must still end: stay armed until `stall_handled`.
            match decide(is_hooked() || stall_sent, silent, stall_sent) {
                Action::Nothing => {}
                Action::Cancel => {
                    STALL_SENT.store(true, Ordering::SeqCst);
                    // Give the keyboard back now, without waiting for the
                    // loop: Windows stops calling our hook at once.
                    unhook();
                    let h = NOTIFY.load(Ordering::SeqCst);
                    unsafe {
                        let _ = PostMessageW(Some(HWND(h as *mut _)), WM_WATCHDOG, WPARAM(0), LPARAM(0));
                    }
                }
                Action::Exit => {
                    // No cleanup that could block: the OS removes the hook.
                    std::process::exit(exit_code);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_acts_while_hooked() {
        assert_eq!(decide(false, Duration::from_secs(5), false), Action::Nothing);
    }

    #[test]
    fn cancel_once_then_exit() {
        assert_eq!(decide(true, Duration::from_millis(150), false), Action::Nothing);
        assert_eq!(decide(true, Duration::from_millis(300), false), Action::Cancel);
        assert_eq!(decide(true, Duration::from_millis(500), true), Action::Nothing, "already asked");
        assert_eq!(decide(true, Duration::from_millis(800), true), Action::Exit);
        assert_eq!(decide(true, Duration::from_millis(800), false), Action::Exit);
    }
}
