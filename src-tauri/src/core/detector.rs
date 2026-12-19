//! Unicode-first language detector (no network, no model files).
//!
//! Order of precedence: Hangul -> Han -> Vietnamese diacritics -> Latin.

use super::lang::Lang;

/// Result of script-based detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detected {
    Ko,
    /// Chinese; the variant is a best-effort hint only.
    Zh(Lang),
    Vi,
    En,
    /// Latin text that looks like unaccented Vietnamese shorthand.
    UnknownLatin,
    /// No letters from a Phase-1 script (or an unsupported script).
    Unknown,
}

impl Detected {
    /// Language to report as source when the detection is script-certain.
    pub fn confident_lang(self) -> Option<Lang> {
        match self {
            Detected::Ko => Some(Lang::Ko),
            Detected::Zh(l) => Some(l),
            Detected::Vi => Some(Lang::Vi),
            Detected::En => Some(Lang::En),
            Detected::UnknownLatin | Detected::Unknown => None,
        }
    }

    /// Short badge for the toast (e.g. `ZH`, `KO`, `?`).
    pub fn badge(self) -> &'static str {
        match self {
            Detected::Ko => "KO",
            Detected::Zh(_) => "ZH",
            Detected::Vi => "VI",
            Detected::En => "EN",
            Detected::UnknownLatin | Detected::Unknown => "AUTO",
        }
    }
}

fn is_hangul(c: char) -> bool {
    matches!(c as u32, 0xAC00..=0xD7AF | 0x1100..=0x11FF | 0x3130..=0x318F)
}

fn is_han(c: char) -> bool {
    matches!(c as u32, 0x4E00..=0x9FFF | 0x3400..=0x4DBF | 0xF900..=0xFAFF)
}

fn is_kana(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x30FF | 0x31F0..=0x31FF)
}

/// Precomposed lowercase Latin letters that carry Vietnamese diacritics.
const VI_LETTERS: &str = "àáảãạăằắẳẵặâầấẩẫậèéẻẽẹêềếểễệìíỉĩịòóỏõọôồốổỗộơờớởỡợùúủũụưừứửữựỳýỷỹỵđ";

/// Combining marks used by decomposed (NFD) Vietnamese input.
fn is_vi_combining(c: char) -> bool {
    matches!(c as u32, 0x0300 | 0x0301 | 0x0303 | 0x0309 | 0x0323 | 0x031B | 0x0302 | 0x0306)
}

fn is_vi_letter(c: char) -> bool {
    c.to_lowercase().any(|l| VI_LETTERS.contains(l))
}

/// Distinctive unaccented Vietnamese chat tokens (lowercase).
const VI_SHORTHAND: &[&str] = &[
    "khong", "ko", "hok", "k0", "duoc", "dc", "roi", "chua", "nhe", "nha", "vay", "zay", "oi",
    "ae", "mn", "minh", "tui", "toi", "bn", "gi", "sao", "lam", "lm", "thui", "thoi", "giup",
    "voi", "nay", "kia", "choi", "dang", "cung", "nua", "ne", "nhau", "biet", "bik", "hieu",
    "muon", "dau", "ve", "len", "xuong", "di", "an", "ban", "cho", "dung", "duoi", "trong",
];

const TRAD_ONLY: &str = "這們個來說會對時麼後點過還頭見覺學開關問題實發體經樣應該為爲與讓總從給錢氣電話機車東書買賣歡嗎們隊殺贏輸裝戰圖";
const SIMP_ONLY: &str = "这们个来说会对时么后点过还头见觉学开关问题实发体经样应该为与让总从给钱气电话机车东书买卖欢吗队杀赢输装战图";

fn chinese_variant(text: &str) -> Lang {
    let mut trad = 0usize;
    let mut simp = 0usize;
    for c in text.chars() {
        // A char can appear in both lists only by mistake; count each list independently.
        if TRAD_ONLY.contains(c) && !SIMP_ONLY.contains(c) {
            trad += 1;
        } else if SIMP_ONLY.contains(c) && !TRAD_ONLY.contains(c) {
            simp += 1;
        }
    }
    if trad > simp { Lang::ZhTw } else { Lang::ZhCn }
}

fn latin_tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(|t| t.to_ascii_lowercase())
        .collect()
}

/// How many words of `text` are typical unaccented Vietnamese chat words.
pub fn vi_shorthand_markers(text: &str) -> usize {
    latin_tokens(text).iter().filter(|t| VI_SHORTHAND.contains(&t.as_str())).count()
}

fn looks_like_unaccented_vi(text: &str) -> bool {
    let tokens = latin_tokens(text);
    if tokens.is_empty() {
        return false;
    }
    let markers = vi_shorthand_markers(text);
    markers >= 2 && markers * 2 >= tokens.len()
}

/// Detect the dominant Phase-1 language of `text`.
pub fn detect(text: &str) -> Detected {
    let mut hangul = 0usize;
    let mut han = 0usize;
    let mut kana = 0usize;
    let mut vi = 0usize;
    let mut latin = 0usize;
    let mut other_letters = 0usize;
    let mut prev_latin = false;

    for c in text.chars() {
        if is_hangul(c) {
            hangul += 1;
        } else if is_han(c) {
            han += 1;
        } else if is_kana(c) {
            kana += 1;
        } else if is_vi_combining(c) && prev_latin {
            vi += 1;
        } else if c.is_ascii_alphabetic() {
            latin += 1;
        } else if c.is_alphabetic() {
            if is_vi_letter(c) {
                vi += 1;
            } else {
                other_letters += 1;
            }
        }
        prev_latin = c.is_ascii_alphabetic() || is_vi_letter(c);
    }

    if hangul > 0 && hangul >= han {
        return Detected::Ko;
    }
    if han > 0 {
        // Han + kana is Japanese: not a Phase-1 language, let the provider decide.
        if kana > 0 {
            return Detected::Unknown;
        }
        return Detected::Zh(chinese_variant(text));
    }
    if kana > 0 {
        return Detected::Unknown;
    }
    if vi > 0 {
        return Detected::Vi;
    }
    if latin > 0 && latin >= other_letters {
        if looks_like_unaccented_vi(text) {
            return Detected::UnknownLatin;
        }
        return Detected::En;
    }
    Detected::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vietnamese_with_accents() {
        assert_eq!(detect("Bạn đang ở đâu vậy?"), Detected::Vi);
        assert_eq!(detect("được rồi"), Detected::Vi);
        // Decomposed (NFD) input: "a" + combining acute.
        assert_eq!(detect("ca\u{0301} pha"), Detected::Vi);
    }

    #[test]
    fn vietnamese_without_accents() {
        assert_eq!(detect("di dau vay"), Detected::UnknownLatin);
        assert_eq!(detect("ko dc roi"), Detected::UnknownLatin);
    }

    #[test]
    fn english() {
        assert_eq!(detect("Where are you going?"), Detected::En);
        assert_eq!(detect("I have an apple"), Detected::En);
    }

    #[test]
    fn chinese_simplified_and_traditional() {
        assert_eq!(detect("你们在哪里？"), Detected::Zh(Lang::ZhCn));
        assert_eq!(detect("你們在哪裡？這個"), Detected::Zh(Lang::ZhTw));
        // Ambiguous characters default to simplified.
        assert_eq!(detect("你好"), Detected::Zh(Lang::ZhCn));
    }

    #[test]
    fn korean() {
        assert_eq!(detect("안녕하세요"), Detected::Ko);
        assert_eq!(detect("ㅋㅋㅋ 미드 가자"), Detected::Ko);
    }

    #[test]
    fn mixed_gaming_slang() {
        assert_eq!(detect("gg 打野来一下"), Detected::Zh(Lang::ZhCn));
        assert_eq!(detect("mid 갱 와줘 plz"), Detected::Ko);
        assert_eq!(detect("go mid 123 !!!"), Detected::En);
    }

    #[test]
    fn unsupported_or_empty() {
        assert_eq!(detect("123 !!! 🎮"), Detected::Unknown);
        assert_eq!(detect("こんにちは"), Detected::Unknown);
        assert_eq!(detect("日本語です"), Detected::Unknown);
    }
}
