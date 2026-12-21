//! Smart routing: decides source/target for inbound & outbound flows.

use super::detector::{Detected, vi_shorthand_markers};
use super::lang::Lang;
use super::latin;

/// Direction of a translation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Inbound,
    Outbound,
}

/// A routed translation job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    pub direction: Direction,
    /// `None` lets the provider auto-detect.
    pub source: Option<Lang>,
    pub target: Lang,
}

/// Why an inbound message is not translated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteSkip {
    /// Confidently in the user's own language.
    AlreadyNative,
}

/// Route an inbound (read) message to the user's native language.
pub fn route_inbound(detected: Detected, native: Lang) -> Result<Route, RouteSkip> {
    let is_native = match detected {
        Detected::Zh(_) => native.is_chinese(),
        other => other.confident_lang() == Some(native),
    };
    if is_native {
        return Err(RouteSkip::AlreadyNative);
    }
    // Only script-certain detections are passed as a source hint; ambiguous Latin
    // text (English vs. unaccented Vietnamese vs. others) is left to the provider.
    let source = match detected {
        Detected::Ko | Detected::Zh(_) | Detected::Vi | Detected::Script(_) => detected.confident_lang(),
        Detected::En | Detected::Latin(_) | Detected::UnknownLatin | Detected::Unknown => None,
    };
    Ok(Route { direction: Direction::Inbound, source, target: native })
}

/// Route an outbound (write) message from native to the chosen target.
pub fn route_outbound(native: Lang, target: Lang) -> Route {
    Route { direction: Direction::Outbound, source: Some(native), target }
}

/// Languages selectable as outbound targets, in canonical order, excluding native.
pub fn target_cycle(enabled: &[Lang], native: Lang) -> Vec<Lang> {
    let mut out: Vec<Lang> = Lang::ALL
        .iter()
        .copied()
        .filter(|l| *l != native && enabled.contains(l))
        .collect();
    if out.is_empty() {
        out = Lang::DEFAULT_ENABLED.iter().copied().filter(|l| *l != native).collect();
    }
    out
}

/// What the Quick-Input bar does with its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarMode {
    /// The user's own message: translate it to the target language and copy it.
    Send,
    /// Someone else's message pasted in: show what it means in the user's language.
    Read,
}

/// Text in another script than the user's own is someone else's message. Latin
/// text is ambiguous (English vs. unaccented Vietnamese vs. "go mid"), so it only
/// counts as someone else's when it was pasted and has no Vietnamese shorthand.
pub fn bar_mode(text: &str, detected: Detected, native: Lang, pasted: bool) -> BarMode {
    let foreign = match detected {
        Detected::Ko => native != Lang::Ko,
        Detected::Zh(_) => !native.is_chinese(),
        Detected::Vi => native != Lang::Vi,
        Detected::Script(l) => native != l,
        Detected::Latin(l) => native != l && pasted && vi_shorthand_markers(text) < 2,
        Detected::En => native != Lang::En && pasted && vi_shorthand_markers(text) == 0,
        // Known foreign words, only which language is unclear ("la cabra").
        Detected::UnknownLatin => pasted && vi_shorthand_markers(text) == 0 && latin::guess(text).is_some_and(|g| g.lang != native),
        Detected::Unknown => false,
    };
    if foreign { BarMode::Read } else { BarMode::Send }
}

/// The language to answer a message written in `source`, if the user sends in it.
pub fn reply_lang(source: Option<Lang>, cycle: &[Lang]) -> Option<Lang> {
    let src = source?;
    if cycle.contains(&src) {
        return Some(src);
    }
    if src.is_chinese() {
        return cycle.iter().copied().find(|l| l.is_chinese());
    }
    None
}

/// Next target when the user presses Tab in the Quick-Input bar.
pub fn next_target(enabled: &[Lang], native: Lang, current: Lang) -> Lang {
    let cycle = target_cycle(enabled, native);
    match cycle.iter().position(|l| *l == current) {
        Some(i) => cycle[(i + 1) % cycle.len()],
        None => cycle[0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inbound_skips_native() {
        assert_eq!(route_inbound(Detected::Vi, Lang::Vi), Err(RouteSkip::AlreadyNative));
        assert_eq!(route_inbound(Detected::En, Lang::En), Err(RouteSkip::AlreadyNative));
        assert_eq!(route_inbound(Detected::Zh(Lang::ZhTw), Lang::ZhCn), Err(RouteSkip::AlreadyNative));
    }

    #[test]
    fn inbound_routes_foreign_to_native() {
        let r = route_inbound(Detected::Zh(Lang::ZhCn), Lang::Vi).unwrap();
        assert_eq!(r, Route { direction: Direction::Inbound, source: Some(Lang::ZhCn), target: Lang::Vi });
        let r = route_inbound(Detected::Ko, Lang::Vi).unwrap();
        assert_eq!(r.source, Some(Lang::Ko));
        // English is ambiguous Latin: auto-detect.
        let r = route_inbound(Detected::En, Lang::Vi).unwrap();
        assert_eq!(r.source, None);
        assert_eq!(r.target, Lang::Vi);
    }

    #[test]
    fn inbound_unsure_latin_still_translates() {
        // Unaccented Vietnamese for an English reader.
        let r = route_inbound(Detected::UnknownLatin, Lang::En).unwrap();
        assert_eq!(r.source, None);
        // Not confident => not skipped even when native is vi.
        assert!(route_inbound(Detected::UnknownLatin, Lang::Vi).is_ok());
    }

    #[test]
    fn outbound_route() {
        let r = route_outbound(Lang::Vi, Lang::ZhCn);
        assert_eq!(r, Route { direction: Direction::Outbound, source: Some(Lang::Vi), target: Lang::ZhCn });
    }

    #[test]
    fn tab_cycle_skips_native() {
        let all = Lang::DEFAULT_ENABLED.to_vec();
        assert_eq!(next_target(&all, Lang::Vi, Lang::ZhCn), Lang::ZhTw);
        assert_eq!(next_target(&all, Lang::Vi, Lang::ZhTw), Lang::Ko);
        assert_eq!(next_target(&all, Lang::Vi, Lang::Ko), Lang::En);
        assert_eq!(next_target(&all, Lang::Vi, Lang::En), Lang::ZhCn);
        let enabled = vec![Lang::Ko, Lang::Vi];
        assert_eq!(target_cycle(&enabled, Lang::Vi), vec![Lang::Ko]);
        assert_eq!(next_target(&enabled, Lang::Vi, Lang::Ko), Lang::Ko);
    }

    fn mode(text: &str, native: Lang, pasted: bool) -> BarMode {
        bar_mode(text, crate::core::detector::detect(text), native, pasted)
    }

    #[test]
    fn bar_reads_other_scripts_and_sends_own_words() {
        // Pasted or typed: Chinese and Korean are someone else's words for a VI user.
        assert_eq!(mode("兄弟们，等我复活", Lang::Vi, false), BarMode::Read);
        assert_eq!(mode("미드 가자", Lang::Vi, true), BarMode::Read);
        // The user's own Vietnamese, with or without accents, is sent.
        assert_eq!(mode("đi rừng đi", Lang::Vi, false), BarMode::Send);
        assert_eq!(mode("di rung di", Lang::Vi, true), BarMode::Send);
        // Typed English words ("go mid now") are the user's own message...
        assert_eq!(mode("go mid now", Lang::Vi, false), BarMode::Send);
        // ...pasted English is someone else's, unless it reads as Vietnamese shorthand.
        assert_eq!(mode("where are you going", Lang::Vi, true), BarMode::Read);
        assert_eq!(mode("ok ban oi len di", Lang::Vi, true), BarMode::Send);
        // A Chinese user's own Chinese is sent; Vietnamese is read.
        assert_eq!(mode("我们去打龙", Lang::ZhCn, false), BarMode::Send);
        assert_eq!(mode("Bạn ở đâu vậy?", Lang::ZhCn, false), BarMode::Read);
        assert_eq!(mode("where are you", Lang::En, true), BarMode::Send);
    }

    #[test]
    fn reply_in_the_senders_language_when_possible() {
        let cycle = vec![Lang::ZhCn, Lang::Ko, Lang::En];
        assert_eq!(reply_lang(Some(Lang::Ko), &cycle), Some(Lang::Ko));
        // Traditional Chinese while only Simplified is enabled: still Chinese.
        assert_eq!(reply_lang(Some(Lang::ZhTw), &cycle), Some(Lang::ZhCn));
        assert_eq!(reply_lang(Some(Lang::Vi), &cycle), None);
        assert_eq!(reply_lang(None, &cycle), None);
    }
}
