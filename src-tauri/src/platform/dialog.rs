//! Native message box for failures that happen before any window exists, so the
//! app never just vanishes on startup.

use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
use windows::core::HSTRING;

/// Bilingual (vi/en): settings, and with them the UI language, may not be loaded.
pub fn startup_failed(code: &str) {
    let text = format!(
        "ZeroConflict Translator không khởi động được.\n\
         Thử: khởi động lại máy, cài/cập nhật Microsoft Edge WebView2 Runtime, rồi mở lại app.\n\n\
         ZeroConflict Translator could not start.\n\
         Try: restart Windows, install/update the Microsoft Edge WebView2 Runtime, then open the app again.\n\n\
         ({code})"
    );
    // SAFETY: modal message box with owned UTF-16 strings and no owner window.
    unsafe {
        MessageBoxW(None, &HSTRING::from(text), &HSTRING::from("ZeroConflict Translator"), MB_OK | MB_ICONERROR);
    }
}
