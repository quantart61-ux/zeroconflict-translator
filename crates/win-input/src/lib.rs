//! Direct typing into the window in front (see docs/IME_ARCHITECTURE.md and
//! CLAUDE.md rule 7). Windows only, and only ever run in its own process:
//! the PoC binary, or the main app started with `--direct-typing`.
//!
//! - `keylogic`: pure decisions of the keyboard hook (unit tested, incl. the
//!   no-stuck-key property test).
//! - `hook`: the `WH_KEYBOARD_LL` shell around `keylogic`, installed only
//!   while a typing session runs.
//! - `foreground`, `preview`, `output`: focus watch, preview box, sending.
//! - `elevation`: refuses to start when Windows would drop our keys (a game
//!   run as administrator), without opening the game's process.
//! - `app`: the message loop that ties them together.

pub mod keylogic;

#[cfg(windows)]
mod app;
#[cfg(windows)]
pub mod elevation;
#[cfg(windows)]
mod foreground;
#[cfg(windows)]
mod hook;
#[cfg(windows)]
mod output;
#[cfg(windows)]
mod preview;
#[cfg(windows)]
mod refine;
mod watchdog;

#[cfg(windows)]
pub use app::{Options, exit, run};

/// Command-line flag the main app uses to start itself as the helper.
pub const HELPER_FLAG: &str = "--direct-typing";
/// Followed by the app's process id: the helper quits when it exits.
pub const PARENT_FLAG: &str = "--parent";
/// Followed by the name of the local pipe for the AI tier (chosen by the app).
pub const PIPE_FLAG: &str = "--pipe";

/// Read the user's keys as VNI instead of Telex.
pub const VNI_FLAG: &str = "--vni";

/// Prefix every pipe name must have (`\\.\pipe\` is the local namespace).
pub const PIPE_PREFIX: &str = r"\\.\pipe\ZeroConflictTranslator-";

/// The second pipe of a link, for answers (app -> helper). Requests use
/// `name` itself. Two one-way pipes, because Windows serializes reads and
/// writes on one synchronous handle: a blocked read would hold back a new
/// request until the slow AI answered.
pub fn reply_pipe(name: &str) -> String {
    format!("{name}-replies")
}

/// Parse `--pipe <name>`; only names under `PIPE_PREFIX` are accepted.
pub fn pipe_from_args<I: IntoIterator<Item = String>>(args: I) -> Option<String> {
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        if a == PIPE_FLAG {
            let name = it.next()?;
            let tail = name.strip_prefix(PIPE_PREFIX)?;
            return (!tail.is_empty() && tail.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).then_some(name);
        }
    }
    None
}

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

    #[test]
    fn pipe_name_is_read_and_checked() {
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let good = format!("{PIPE_PREFIX}12-ab34");
        assert_eq!(pipe_from_args(args(&["app.exe", PIPE_FLAG, &good])), Some(good.clone()));
        assert_eq!(pipe_from_args(args(&["app.exe", PIPE_FLAG, r"\\server\pipe\x"])), None, "remote pipes refused");
        assert_eq!(pipe_from_args(args(&["app.exe", PIPE_FLAG, &format!("{PIPE_PREFIX}a\\b")])), None);
        assert_eq!(pipe_from_args(args(&["app.exe", PIPE_FLAG, PIPE_PREFIX])), None);
        assert_eq!(pipe_from_args(args(&["app.exe"])), None);
    }
}