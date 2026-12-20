//! Windows integration. Everything OS-specific lives here so `core/` stays pure.

#[cfg(windows)]
pub mod clipboard;
#[cfg(windows)]
pub mod cursor;
#[cfg(windows)]
pub mod dialog;
#[cfg(windows)]
pub mod direct_typing;
#[cfg(windows)]
pub mod ocr;
#[cfg(windows)]
pub mod refine_link;
#[cfg(windows)]
pub mod screen_capture;
#[cfg(windows)]
pub mod focus;
pub mod game;
#[cfg(windows)]
pub mod key_page;
pub mod locale;
#[cfg(windows)]
pub mod monitor;
#[cfg(windows)]
pub mod send_input;
#[cfg(windows)]
pub mod window_style;
