//! Direct typing into the window in front (see docs/IME_ARCHITECTURE.md and
//! CLAUDE.md rule 7). Windows only, and only ever run in its own process:
//! the PoC binary, or the main app started with `--direct-typing`.
//!
//! - `keylogic`: pure decisions of the keyboard hook (unit tested, incl. the
//!   no-stuck-key property test).
//! - `hook`: the `WH_KEYBOARD_LL` shell around `keylogic`, installed only
//!   while a typing session runs.
//! - `foreground`, `preview`, `output`: focus watch, preview box, sending.
//! - `app`: the message loop that ties them together.

pub mod keylogic;

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod foreground;
#[cfg(windows)]
mod hook;
#[cfg(windows)]
mod output;
#[cfg(windows)]
mod preview;

#[cfg(windows)]
pub use app::{Options, exit, run};

/// Command-line flag the main app uses to start itself as the helper.
pub const HELPER_FLAG: &str = "--direct-typing";
/// Followed by the app's process id: the helper quits when it exits.
pub const PARENT_FLAG: &str = "--parent";

/// Parse `--parent <pid>` from the helper's arguments.
pub fn parent_from_args<I: IntoIterator<Item = String>>(args: I) -> Option<u32> {
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        if a == PARENT_FLAG {
            return it.next()?.parse().ok();
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parent_pid_is_read_from_args() {
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(parent_from_args(args(&["app.exe", HELPER_FLAG, PARENT_FLAG, "4242"])), Some(4242));
        assert_eq!(parent_from_args(args(&["app.exe", HELPER_FLAG])), None);
        assert_eq!(parent_from_args(args(&["app.exe", PARENT_FLAG, "x"])), None);
        assert_eq!(parent_from_args(args(&["app.exe", PARENT_FLAG])), None);
    }
}