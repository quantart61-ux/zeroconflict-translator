//! Fixed sample phrases for the PoC. Typing a key (ASCII, no diacritics) shows
//! the mapped sentence; anything else is sent as typed.
//!
//! The set deliberately covers Vietnamese with diacritics, Korean, Chinese,
//! a Han character outside the BMP (surrogate pair) and a long sentence, so a
//! dropped last character or a split surrogate shows up immediately.

const PHRASES: &[(&str, &str)] = &[
    ("dirung", "go jungle"),
    ("gg", "gg wp"),
    ("vi", "Đi rừng đi, mid nguy hiểm rồi!"),
    ("ko", "정글 갱 와줘, 미드 위험해"),
    ("zh", "我们去打小龙吧"),
    ("zhx", "𠮷野家 𠀋 test"),
    ("long", "Mọi người gom lại mid, đợi bên mình có lại tốc biến rồi hãy giao tranh nhé"),
    ("ff", "Đầu hàng đi, 15 phút rồi"),
];

/// The sentence to send for `typed`: a sample phrase when the key matches
/// (case-insensitive, spaces ignored), otherwise `None` (send as typed).
pub fn lookup(typed: &str) -> Option<&'static str> {
    let key: String = typed.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_lowercase();
    PHRASES.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_ignoring_case_and_spaces() {
        assert_eq!(lookup("di rung"), Some("go jungle"));
        assert_eq!(lookup("DiRung"), Some("go jungle"));
        assert_eq!(lookup("vi"), Some("Đi rừng đi, mid nguy hiểm rồi!"));
    }

    #[test]
    fn unknown_text_is_not_mapped() {
        assert_eq!(lookup("hello"), None);
        assert_eq!(lookup(""), None);
    }

    #[test]
    fn sample_set_covers_the_hard_cases() {
        assert!(lookup("long").unwrap().chars().count() > 50);
        assert!(lookup("zhx").unwrap().encode_utf16().count() > lookup("zhx").unwrap().chars().count());
        assert!(lookup("ko").unwrap().chars().any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c)));
    }
}
