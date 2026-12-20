//! The Windows display language, read once on a first run to pick the
//! interface language. Read-only; changes nothing in Windows.

use crate::core::lang::Lang;
use crate::core::settings::lang_from_langid;

/// `None` when Windows shows a language the app has no words for.
#[cfg(windows)]
pub fn windows_lang() -> Option<Lang> {
    // SAFETY: no arguments, no pointers; returns the user's UI LANGID.
    let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    lang_from_langid(id)
}

#[cfg(not(windows))]
pub fn windows_lang() -> Option<Lang> {
    None
}
