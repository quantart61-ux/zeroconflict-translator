//! Pre-flight pipeline: sanitize -> sensitive filter -> prefix clean -> noise filter
//! -> detect -> route. Pure; the caller handles pause, anti-loop and privacy flags.

use super::detector::{Detected, detect};
use super::filters::{MAX_TEXT_CHARS, SkipReason, check_text};
use super::lang::Lang;
use super::prefix_cleaner::clean_chat_prefix;
use super::router::{Route, RouteSkip, route_inbound, route_outbound};
use crate::security::sanitizer::sanitize_text;
use crate::security::secret_filter::detect_sensitive;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prepared {
    pub text: String,
    pub detected: Detected,
    pub route: Route,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InboundSkip {
    Filter(SkipReason),
    Route(RouteSkip),
}

pub fn prepare_inbound(
    raw: &str,
    native: Lang,
    max_chars: usize,
    strip_prefix: bool,
) -> Result<Prepared, InboundSkip> {
    let sanitized = sanitize_text(raw);
    // Secrets are checked on the full text, before the prefix cleaner can hide context.
    if let Some(kind) = detect_sensitive(&sanitized) {
        return Err(InboundSkip::Filter(SkipReason::Sensitive(kind)));
    }
    let text = if strip_prefix { clean_chat_prefix(&sanitized) } else { sanitized };
    check_text(&text, max_chars).map_err(InboundSkip::Filter)?;
    let detected = detect(&text);
    let route = route_inbound(detected, native).map_err(InboundSkip::Route)?;
    Ok(Prepared { text, detected, route })
}

/// Outbound text was typed deliberately: only emptiness, length and secrets are checked.
pub fn prepare_outbound(raw: &str, native: Lang, target: Lang) -> Result<Prepared, SkipReason> {
    let text = sanitize_text(raw);
    if text.trim().is_empty() {
        return Err(SkipReason::Empty);
    }
    if text.chars().count() > MAX_TEXT_CHARS {
        return Err(SkipReason::TooLong);
    }
    if let Some(kind) = detect_sensitive(&text) {
        return Err(SkipReason::Sensitive(kind));
    }
    Ok(Prepared { detected: detect(&text), route: route_outbound(native, target), text })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::router::Direction;

    #[test]
    fn inbound_full_pipeline() {
        let p = prepare_inbound("[21:05] 玩家123: 快来中路\u{200B}", Lang::Vi, 500, true).unwrap();
        assert_eq!(p.text, "快来中路");
        assert_eq!(p.route.direction, Direction::Inbound);
        assert_eq!(p.route.target, Lang::Vi);
        assert_eq!(p.route.source, Some(Lang::ZhCn));
    }

    #[test]
    fn inbound_skips() {
        assert_eq!(
            prepare_inbound("[21:05] Player: gg", Lang::Vi, 500, true),
            Err(InboundSkip::Filter(SkipReason::Slang))
        );
        assert_eq!(
            prepare_inbound("mình đi mid nhé", Lang::Vi, 500, true),
            Err(InboundSkip::Route(RouteSkip::AlreadyNative))
        );
        assert!(matches!(
            prepare_inbound("Player: sk-abcdefghijklmnopqrstuvwxyz0123", Lang::Vi, 500, true),
            Err(InboundSkip::Filter(SkipReason::Sensitive(_)))
        ));
    }

    #[test]
    fn prefix_cleaner_toggle() {
        let p = prepare_inbound("Player_1: 你好吗", Lang::Vi, 500, false).unwrap();
        assert_eq!(p.text, "Player_1: 你好吗");
    }

    #[test]
    fn outbound() {
        let p = prepare_outbound("  đi mid nhé ", Lang::Vi, Lang::ZhCn).unwrap();
        assert_eq!(p.text, "đi mid nhé");
        assert_eq!(p.route.source, Some(Lang::Vi));
        assert_eq!(prepare_outbound("   ", Lang::Vi, Lang::Ko), Err(SkipReason::Empty));
        assert_eq!(prepare_outbound(&"a".repeat(501), Lang::Vi, Lang::Ko), Err(SkipReason::TooLong));
        // Short slang is allowed outbound (the user typed it on purpose).
        assert!(prepare_outbound("gg", Lang::Vi, Lang::Ko).is_ok());
    }
}
