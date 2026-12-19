//! Smart routing: decides source/target for inbound & outbound flows.

use super::detector::Detected;
use super::lang::Lang;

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
        Detected::Ko | Detected::Zh(_) | Detected::Vi => detected.confident_lang(),
        Detected::En | Detected::UnknownLatin | Detected::Unknown => None,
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
        out = Lang::ALL.iter().copied().filter(|l| *l != native).collect();
    }
    out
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
        let all = Lang::ALL.to_vec();
        assert_eq!(next_target(&all, Lang::Vi, Lang::ZhCn), Lang::ZhTw);
        assert_eq!(next_target(&all, Lang::Vi, Lang::ZhTw), Lang::Ko);
        assert_eq!(next_target(&all, Lang::Vi, Lang::Ko), Lang::En);
        assert_eq!(next_target(&all, Lang::Vi, Lang::En), Lang::ZhCn);
        let enabled = vec![Lang::Ko, Lang::Vi];
        assert_eq!(target_cycle(&enabled, Lang::Vi), vec![Lang::Ko]);
        assert_eq!(next_target(&enabled, Lang::Vi, Lang::Ko), Lang::Ko);
    }
}
