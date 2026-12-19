//! Hotkey string parsing/validation (pure). Registration lives in the app layer.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    /// Normalized key name: `A`-`Z`, `0`-`9`, `F1`-`F24`, `Space`, `Enter`, ...
    pub key: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HotkeyError {
    Empty,
    NoModifier,
    UnknownKey,
    DuplicateKey,
}

/// Non-blocking warning shown next to the hotkey field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HotkeyWarning {
    /// Combination used by Windows itself (e.g. `Alt+Space`, `Alt+Tab`).
    SystemReserved,
    /// Clashes with basic editing shortcuts (`Ctrl+C`, `Ctrl+V`, ...).
    EditingShortcut,
}

const NAMED_KEYS: &[&str] = &[
    "Space", "Enter", "Tab", "Backspace", "Delete", "Insert", "Home", "End", "PageUp",
    "PageDown", "Up", "Down", "Left", "Right", "Escape", "Backquote", "Minus", "Equal",
    "BracketLeft", "BracketRight", "Backslash", "Semicolon", "Quote", "Comma", "Period", "Slash",
];

fn normalize_key(raw: &str) -> Option<String> {
    let k = raw.trim();
    if k.chars().count() == 1 {
        let c = k.chars().next()?.to_ascii_uppercase();
        if c.is_ascii_alphanumeric() {
            return Some(c.to_string());
        }
        return match c {
            '`' => Some("Backquote".into()),
            '-' => Some("Minus".into()),
            '=' => Some("Equal".into()),
            ',' => Some("Comma".into()),
            '.' => Some("Period".into()),
            '/' => Some("Slash".into()),
            ';' => Some("Semicolon".into()),
            _ => None,
        };
    }
    let upper = k.to_ascii_uppercase();
    if let Some(Ok(n)) = upper.strip_prefix('F').map(str::parse::<u8>)
        && (1..=24).contains(&n)
    {
        return Some(format!("F{n}"));
    }
    let alias = match upper.as_str() {
        "ESC" => "Escape",
        "RETURN" => "Enter",
        "DEL" => "Delete",
        "ARROWUP" => "Up",
        "ARROWDOWN" => "Down",
        "ARROWLEFT" => "Left",
        "ARROWRIGHT" => "Right",
        _ => "",
    };
    if !alias.is_empty() {
        return Some(alias.into());
    }
    NAMED_KEYS.iter().find(|n| n.eq_ignore_ascii_case(k)).map(|n| (*n).to_string())
}

impl Hotkey {
    pub fn parse(s: &str) -> Result<Hotkey, HotkeyError> {
        let parts: Vec<&str> = s.split('+').map(str::trim).filter(|p| !p.is_empty()).collect();
        if parts.is_empty() {
            return Err(HotkeyError::Empty);
        }
        let mut hk = Hotkey { ctrl: false, alt: false, shift: false, win: false, key: String::new() };
        for p in parts {
            match p.to_ascii_lowercase().as_str() {
                "ctrl" | "control" | "commandorcontrol" | "cmdorctrl" => hk.ctrl = true,
                "alt" | "option" => hk.alt = true,
                "shift" => hk.shift = true,
                "win" | "super" | "meta" | "cmd" => hk.win = true,
                _ => {
                    if !hk.key.is_empty() {
                        return Err(HotkeyError::DuplicateKey);
                    }
                    hk.key = normalize_key(p).ok_or(HotkeyError::UnknownKey)?;
                }
            }
        }
        if hk.key.is_empty() {
            return Err(HotkeyError::UnknownKey);
        }
        if !(hk.ctrl || hk.alt || hk.win) {
            // Shift alone (or nothing) would capture normal typing in games.
            return Err(HotkeyError::NoModifier);
        }
        Ok(hk)
    }

    /// Canonical display form, e.g. `Ctrl+Alt+T`.
    pub fn to_display(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        if self.win {
            parts.push("Win");
        }
        parts.push(&self.key);
        parts.join("+")
    }

    /// Form accepted by the global-shortcut plugin (`Control+Alt+KeyT`).
    pub fn to_accelerator(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.ctrl {
            parts.push("Control".into());
        }
        if self.alt {
            parts.push("Alt".into());
        }
        if self.shift {
            parts.push("Shift".into());
        }
        if self.win {
            parts.push("Super".into());
        }
        let key = &self.key;
        let code = if key.len() == 1 && key.chars().all(|c| c.is_ascii_uppercase()) {
            format!("Key{key}")
        } else if key.len() == 1 && key.chars().all(|c| c.is_ascii_digit()) {
            format!("Digit{key}")
        } else {
            match key.as_str() {
                "Up" => "ArrowUp".into(),
                "Down" => "ArrowDown".into(),
                "Left" => "ArrowLeft".into(),
                "Right" => "ArrowRight".into(),
                other => other.into(),
            }
        };
        parts.push(code);
        parts.join("+")
    }

    pub fn warning(&self) -> Option<HotkeyWarning> {
        let only_alt = self.alt && !self.ctrl && !self.win;
        let k = self.key.as_str();
        if self.win
            || (only_alt && matches!(k, "Space" | "Tab" | "F4" | "Escape" | "Enter"))
            || (self.ctrl && self.alt && k == "Delete")
            || (self.ctrl && self.shift && k == "Escape")
            || (self.ctrl && k == "Escape")
        {
            return Some(HotkeyWarning::SystemReserved);
        }
        let only_ctrl = self.ctrl && !self.alt && !self.shift && !self.win;
        if only_ctrl && matches!(k, "C" | "V" | "X" | "Z" | "Y" | "A" | "S") {
            return Some(HotkeyWarning::EditingShortcut);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_default() {
        let h = Hotkey::parse("Ctrl+Alt+T").unwrap();
        assert_eq!(h.to_display(), "Ctrl+Alt+T");
        assert_eq!(h.to_accelerator(), "Control+Alt+KeyT");
        assert_eq!(h.warning(), None);
        assert_eq!(Hotkey::parse(" ctrl + alt + t ").unwrap(), h);
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(Hotkey::parse(""), Err(HotkeyError::Empty));
        assert_eq!(Hotkey::parse("T"), Err(HotkeyError::NoModifier));
        assert_eq!(Hotkey::parse("Shift+T"), Err(HotkeyError::NoModifier));
        assert_eq!(Hotkey::parse("Ctrl+Alt"), Err(HotkeyError::UnknownKey));
        assert_eq!(Hotkey::parse("Ctrl+T+Y"), Err(HotkeyError::DuplicateKey));
        assert_eq!(Hotkey::parse("Ctrl+Foo"), Err(HotkeyError::UnknownKey));
    }

    #[test]
    fn warns_on_reserved() {
        assert_eq!(Hotkey::parse("Alt+Space").unwrap().warning(), Some(HotkeyWarning::SystemReserved));
        assert_eq!(Hotkey::parse("Alt+Tab").unwrap().warning(), Some(HotkeyWarning::SystemReserved));
        assert_eq!(Hotkey::parse("Win+D").unwrap().warning(), Some(HotkeyWarning::SystemReserved));
        assert_eq!(Hotkey::parse("Ctrl+C").unwrap().warning(), Some(HotkeyWarning::EditingShortcut));
        assert_eq!(Hotkey::parse("Ctrl+Alt+P").unwrap().warning(), None);
    }

    #[test]
    fn function_and_named_keys() {
        assert_eq!(Hotkey::parse("Ctrl+F12").unwrap().to_accelerator(), "Control+F12");
        assert_eq!(Hotkey::parse("Alt+Shift+1").unwrap().to_accelerator(), "Alt+Shift+Digit1");
        assert_eq!(Hotkey::parse("Ctrl+Alt+space").unwrap().to_display(), "Ctrl+Alt+Space");
    }
}
