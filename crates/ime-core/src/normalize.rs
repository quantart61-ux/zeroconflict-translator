//! Vietnamese chat normalizer: spells out chat abbreviations before the
//! sentence goes to the AI, so it translates "mọi người đi mid" rather than
//! guessing what "mn" means.
//!
//! Rules (the user's design, 2026-12-21):
//! - Only whole words are replaced. Anything with a digit ("50k", "r2") and
//!   any word not in the table are kept as typed.
//! - A word with two common meanings is replaced only when the words around
//!   it settle which one; otherwise it is kept and the AI reads it from the
//!   whole sentence:
//!   - "k": "không" unless it follows a number or "bn" ("50 k", "bn k":
//!     thousand);
//!   - "bn": "bạn", but kept before a quantity word ("bn tiền" is "bao nhiêu");
//!   - "gj": "gì" after another word ("lm gj"); alone or first it is kept
//!     ("gj" is "good job" in game chat);
//!   - "r": "rồi" when it ends the sentence or a clause, and not after a word
//!     about skills ("dùng r" is the R skill);
//!   - "nt": "nhắn tin" before a word saying to whom ("nt cho mình");
//!     otherwise kept ("nt" is "nice try").
//! - Never adds diacritics to unmarked words ("di" may be đi, dì or dí), never
//!   corrects spelling ("ganh" may be "gank" or "ganh tị"), never changes
//!   names, champions or English words: the AI reads those in context.
//!
//! Pure function, no Win32, no network.

/// Always the same meaning in chat.
const PLAIN: &[(&str, &str)] = &[
    ("ko", "không"),
    ("kh", "không"),
    ("hok", "không"),
    ("hong", "không"),
    ("dc", "được"),
    ("đc", "được"),
    ("mn", "mọi người"),
    ("mng", "mọi người"),
    ("mk", "mình"),
    ("mik", "mình"),
    ("j", "gì"),
    ("rùi", "rồi"),
    ("nx", "nữa"),
    ("cx", "cũng"),
    ("ib", "inbox"),
];

/// After these, "r" is the R skill, not "rồi".
const SKILL_WORDS: &[&str] = &["dùng", "dung", "bật", "bat", "chiêu", "chieu", "skill", "xài", "xai", "combo", "ulti", "ult", "nút", "nut", "phím", "phim", "q", "w", "e"];
/// After "bn", these mean "bao nhiêu".
const QUANTITY_WORDS: &[&str] = &[
    "tiền", "tien", "tuổi", "tuoi", "giờ", "gio", "phút", "phut", "giây", "giay", "cái", "cai", "lần", "lan", "lâu", "lau", "người", "nguoi", "điểm", "diem", "vàng", "vang", "k", "%",
];
/// After "nt", these say to whom: "nhắn tin".
const TO_WHOM: &[&str] = &["cho", "với", "voi", "vs", "mình", "minh", "mk", "mik", "tôi", "toi", "t", "bạn", "ban", "bn", "tao", "tui", "em", "anh", "chị", "chi", "đi", "di"];

/// One word with the punctuation around it.
struct Word<'a> {
    lead: &'a str,
    core: &'a str,
    trail: &'a str,
}

fn split(token: &str) -> Word<'_> {
    let start = token.find(|c: char| c.is_alphanumeric() || c == '%').unwrap_or(token.len());
    let end = token.rfind(|c: char| c.is_alphanumeric() || c == '%').map_or(start, |i| i + token[i..].chars().next().map_or(1, char::len_utf8));
    Word { lead: &token[..start], core: &token[start..end.max(start)], trail: &token[end.max(start)..] }
}

/// The sentence with chat abbreviations spelled out (module comment).
pub fn normalize(sentence: &str) -> String {
    let tokens: Vec<&str> = sentence.split_whitespace().collect();
    let words: Vec<Word> = tokens.iter().map(|t| split(t)).collect();
    let lower: Vec<String> = words.iter().map(|w| w.core.to_lowercase()).collect();
    let mut out = Vec::with_capacity(tokens.len());
    for (i, w) in words.iter().enumerate() {
        let word = lower[i].as_str();
        let prev = i.checked_sub(1).map(|p| lower[p].as_str());
        let next = lower.get(i + 1).map(String::as_str);
        // A clause ends here: end of sentence, or punctuation after the word.
        let clause_end = next.is_none() || w.trail.chars().any(|c| matches!(c, ',' | '.' | '!' | '?' | ';' | ':'));
        let expanded = match word {
            _ if word.is_empty() || word.chars().any(|c| c.is_ascii_digit()) => None,
            "k" if prev.is_some_and(|p| p == "bn" || p.chars().all(|c| c.is_ascii_digit())) => None,
            "k" => Some("không"),
            "bn" if next.is_some_and(|n| QUANTITY_WORDS.contains(&n)) => None,
            "bn" => Some("bạn"),
            "gj" if prev.is_some() => Some("gì"),
            "r" if clause_end && !prev.is_some_and(|p| SKILL_WORDS.contains(&p)) && prev.is_some() => Some("rồi"),
            "nt" if next.is_some_and(|n| TO_WHOM.contains(&n)) => Some("nhắn tin"),
            _ => PLAIN.iter().find(|(k, _)| *k == word).map(|(_, v)| *v),
        };
        match expanded {
            Some(v) => out.push(format!("{}{}{}", w.lead, v, w.trail)),
            None => out.push(tokens[i].to_string()),
        }
    }
    out.join(" ")
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn the_users_examples() {
        assert_eq!(normalize("mn di mid di"), "mọi người di mid di", "no diacritics guessed");
        assert_eq!(normalize("ko co flash, doi ti"), "không co flash, doi ti");
        assert_eq!(normalize("mk dang bi ganh"), "mình dang bi ganh", "spelling is the AI's job");
        assert_eq!(normalize("mn đi mid đi"), "mọi người đi mid đi");
        assert_eq!(normalize("ko có flash, đợi tí"), "không có flash, đợi tí");
    }

    #[test]
    fn every_plain_abbreviation() {
        assert_eq!(
            normalize("ko kh hok dc đc mn mk mik j rùi nx cx ib"),
            "không không không được được mọi người mình mình gì rồi nữa cũng inbox"
        );
    }

    #[test]
    fn ambiguous_words_are_kept_unless_the_sentence_settles_them() {
        assert_eq!(normalize("50k thôi"), "50k thôi");
        assert_eq!(normalize("50 k thôi"), "50 k thôi");
        assert_eq!(normalize("k đi đâu"), "không đi đâu");
        assert_eq!(normalize("bn ơi"), "bạn ơi");
        assert_eq!(normalize("bn tiền"), "bn tiền");
        assert_eq!(normalize("bn k"), "bn k", "how many thousand (found by the property test)");
        assert_eq!(normalize("gj"), "gj", "good job");
        assert_eq!(normalize("gj team"), "gj team");
        assert_eq!(normalize("lm gj vậy"), "lm gì vậy");
        assert_eq!(normalize("xong r"), "xong rồi");
        assert_eq!(normalize("xong r, đi thôi"), "xong rồi, đi thôi");
        assert_eq!(normalize("dùng r"), "dùng r", "the R skill");
        assert_eq!(normalize("r của tôi hồi chưa"), "r của tôi hồi chưa");
        assert_eq!(normalize("nt"), "nt", "nice try");
        assert_eq!(normalize("nt cho mình"), "nhắn tin cho mình");
    }

    #[test]
    fn punctuation_case_and_unknown_words_are_kept() {
        assert_eq!(normalize("Ko!"), "không!");
        assert_eq!(normalize("(mn)"), "(mọi người)");
        assert_eq!(normalize("Yasuo dc"), "Yasuo được");
        assert_eq!(normalize("  "), "");
        assert_eq!(normalize("gank bot đi"), "gank bot đi");
    }
}
