//! The game profile of a window (per-game word list for the fast tier).
//!
//! Only names are read: the exe file name from the system process list and the
//! window title (`window-identity`). The game's process is never opened.

use ime_core::games::Game;

#[cfg(windows)]
pub fn of_window(hwnd: isize) -> Option<&'static Game> {
    let id = window_identity::of_window(hwnd)?;
    ime_core::games::find(&id.exe, &id.title)
}

#[cfg(not(windows))]
pub fn of_window(_hwnd: isize) -> Option<&'static Game> {
    None
}