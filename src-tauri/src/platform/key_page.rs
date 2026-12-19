//! Open a provider's official "get an API key" page in the user's default browser.
//!
//! The frontend only passes a provider id; the URL comes from this fixed allow-list,
//! so the Settings window can never make the OS open an arbitrary address.

use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, w};

/// Official key pages (HTTPS only). `None` for providers without a single page.
pub fn key_page_url(provider_id: &str) -> Option<&'static str> {
    match provider_id {
        "gemini" => Some("https://aistudio.google.com/apikey"),
        "deepl" => Some("https://www.deepl.com/your-account/keys"),
        "google_cloud" => Some("https://console.cloud.google.com/apis/credentials"),
        _ => None,
    }
}

/// Returns false if the provider has no page or the shell refused.
pub fn open_key_page(provider_id: &str) -> bool {
    let Some(url) = key_page_url(provider_id) else { return false };
    let url = HSTRING::from(url);
    // SAFETY: plain ShellExecuteW "open" of a constant https URL; no window handle.
    let r = unsafe { ShellExecuteW(None, w!("open"), &url, None, None, SW_SHOWNORMAL) };
    r.0 as isize > 32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_fixed_https_pages() {
        for id in ["gemini", "deepl", "google_cloud"] {
            assert!(key_page_url(id).unwrap().starts_with("https://"));
        }
        assert_eq!(key_page_url("openai_compatible"), None);
        assert_eq!(key_page_url("mock"), None);
        assert_eq!(key_page_url("https://evil.example"), None);
    }
}
