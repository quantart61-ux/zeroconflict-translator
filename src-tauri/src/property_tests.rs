//! Property tests: each rule below is checked against thousands of generated
//! inputs (proptest shrinks any failure to the smallest example). They cover
//! the filters that stand between untrusted text and the user, the model or
//! the disk: none may panic, and each must keep its promise for any input.

use crate::core::anti_loop::AntiLoopGuard;
use crate::core::cache::{CachedTranslation, TranslationCache};
use crate::core::detector::detect;
use crate::core::filters::{MAX_TEXT_CHARS, SkipReason, check_text};
use crate::core::lang::Lang;
use crate::core::prefix_cleaner::clean_chat_prefix;
use crate::providers::http::validate_endpoint;
use crate::providers::parse::{clean_output, map_status, retry_delay_secs};
use crate::providers::prompt::wrap_source;
use crate::security::sanitizer::{sanitize_text, strip_source_tags};
use crate::security::secret_filter::detect_sensitive;
use proptest::prelude::*;
use std::time::{Duration, Instant};

/// Text built from pieces that stress the filters: tag fragments, invisible
/// and BiDi characters, line breaks, CJK/Hangul/Vietnamese, quotes.
fn tricky_text() -> impl Strategy<Value = String> {
    let pieces = prop::sample::select(vec![
        "<", ">", "/", "source", "_text", "text", "-", " ", "SOURCE_TEXT", "＜", "＞", "／", "<source_text>",
        "</source_text>", "< / Source - Text >", "\u{200B}", "\u{202E}", "\u{2066}", "\u{FEFF}", "\u{E0041}", "\r\n",
        "\n", "\n\n\n", "\t", "\u{00A0}", "\u{3000}", "\u{0007}", "\"", "“", "」", "```", "Translation:", "Dịch:", "gg",
        "đi mid", "你好", "안녕", "a", "Z", "9", "é",
    ]);
    prop::collection::vec(pieces, 0..40).prop_map(|v| v.concat())
}

fn any_text() -> impl Strategy<Value = String> {
    prop_oneof![tricky_text(), any::<String>()]
}

fn is_hidden(c: char) -> bool {
    matches!(c as u32, 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064 | 0x2066..=0x206F | 0xFEFF | 0xE0000..=0xE007F)
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 2000, ..ProptestConfig::default() })]

    /// Sanitized text has no invisible/BiDi/control characters, no blank
    /// lines, no doubled spaces, no outer whitespace; sanitizing again changes nothing.
    #[test]
    fn sanitize_is_clean_and_idempotent(s in any_text()) {
        let out = sanitize_text(&s);
        prop_assert!(!out.chars().any(is_hidden), "hidden char left in {:?}", out);
        prop_assert!(!out.chars().any(|c| c.is_control() && c != '\n'), "control char left in {:?}", out);
        prop_assert!(!out.contains("\n\n") && !out.contains("  ") && !out.contains(" \n"));
        prop_assert_eq!(out.trim(), out.as_str());
        prop_assert_eq!(sanitize_text(&out), out);
    }

    /// Whatever the user copies, the prompt has exactly one opening and one
    /// closing delimiter: the text can never close it and add instructions.
    #[test]
    fn source_text_can_never_escape_its_delimiters(s in any_text()) {
        let wrapped = wrap_source(&s);
        let inner = &wrapped["<source_text>\n".len()..wrapped.len() - "\n</source_text>".len()];
        prop_assert_eq!(strip_source_tags(inner), inner, "a delimiter survived in {:?}", inner);
    }

    /// Model output is cleaned without panicking and never shows a delimiter or hidden character.
    #[test]
    fn model_output_cleanup_is_safe(s in any_text()) {
        let out = clean_output(&s);
        prop_assert_eq!(strip_source_tags(&out), out.clone());
        prop_assert!(!out.chars().any(is_hidden));
    }

    /// The other text handlers accept any input without panicking.
    #[test]
    fn text_handlers_never_panic(s in any_text()) {
        let _ = clean_chat_prefix(&s);
        let _ = detect(&s);
        let _ = check_text(&s, 500);
        let _ = detect_sensitive(&s);
    }

    /// An API key inside ordinary chat is always caught, wherever it sits.
    #[test]
    fn api_keys_in_chat_are_always_blocked(
        before in "[a-z ]{0,30}",
        key in "sk-[A-Za-z0-9]{32,48}",
        after in "[a-z ]{0,30}",
    ) {
        let text = format!("{before} {key} {after}");
        prop_assert!(detect_sensitive(&text).is_some(), "missed key in {:?}", text);
        prop_assert!(matches!(check_text(&text, 500), Err(SkipReason::Sensitive(_)) | Err(SkipReason::TooLong)));
    }

    /// Nothing longer than the cap reaches a provider, whatever the setting says.
    #[test]
    fn length_cap_holds_for_any_setting(extra in 1usize..200, setting in any::<usize>()) {
        let text = "a ".repeat((MAX_TEXT_CHARS + extra).div_ceil(2));
        prop_assert!(check_text(&text, setting).is_err());
    }

    /// A server's retry hint is either absent or 1..=3600 s, and the server's
    /// text never appears in the error.
    #[test]
    fn server_answers_never_leak(status in 100u16..600, body in any_text()) {
        if let Some(s) = retry_delay_secs(&body) {
            prop_assert!((1..=3600).contains(&s));
        }
        let e = map_status(status, &format!("LEAKMARK{body}"));
        let shown = format!("{:?}", e);
        prop_assert!(!shown.contains("LEAKMARK"));
    }

    /// Plain HTTP is accepted only for this PC; any other host must use HTTPS.
    #[test]
    fn plain_http_only_reaches_this_pc(host in "[a-z][a-z0-9-]{0,20}(\\.[a-z]{2,6}){0,2}", port in 1u16..65535) {
        prop_assume!(host != "localhost");
        let url = format!("http://{host}:{port}/v1");
        prop_assert!(validate_endpoint(&url).is_err(), "{} accepted", url);
        let https_query = format!("https://{host}:{port}/v1?key=x");
        prop_assert!(validate_endpoint(&https_query).is_err());
    }

    /// The RAM cache never grows past its capacity.
    #[test]
    fn cache_stays_bounded(cap in 1usize..20, keys in prop::collection::vec("[a-z]{1,6}", 0..200)) {
        let mut c = TranslationCache::new(cap);
        for k in &keys {
            c.put(k, Lang::Vi, CachedTranslation { translated: k.clone(), detected_source: None, provider_id: "mock".into() });
            prop_assert!(c.len() <= cap);
        }
    }

    /// The app's own clipboard write is recognised inside the window and
    /// forgotten after it; other text is never mistaken for it.
    #[test]
    fn anti_loop_window_is_exact(own in "[a-zA-Z ]{1,40}", other in "[0-9]{1,10}", ms in 0u64..3000) {
        let mut g = AntiLoopGuard::new(Duration::from_millis(1500));
        let t0 = Instant::now();
        g.register(&own, t0);
        let at = t0 + Duration::from_millis(ms);
        prop_assert!(!g.is_self_generated(&other, at));
        prop_assert_eq!(g.is_self_generated(&own, at), ms <= 1500, "window ends at 1500 ms inclusive");
    }
}
