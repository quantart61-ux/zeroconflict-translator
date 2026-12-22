//! Unicode-first language detector (no network, no model files).
//!
//! Order of precedence: Hangul -> kana -> Han -> Thai -> Cyrillic -> letters
//! only Vietnamese has -> word lists for Latin letters (`latin.rs`).

use super::lang::Lang;
use super::latin;

/// Result of script-based detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detected {
    Ko,
    /// Chinese; the variant is a best-effort hint only.
    Zh(Lang),
    Vi,
    /// Japanese, Thai or Russian: a script of its own.
    Script(Lang),
    /// Spanish, French, Indonesian...: recognized by its words, less certain.
    Latin(Lang),
    En,
    /// Latin text that looks like unaccented Vietnamese shorthand, or accented
    /// text no word list settles.
    UnknownLatin,
    /// No letters, or an unsupported script.
    Unknown,
}

impl Detected {
    /// Language to report as source when the detection is script-certain.
    pub fn confident_lang(self) -> Option<Lang> {
        match self {
            Detected::Ko => Some(Lang::Ko),
            Detected::Zh(l) => Some(l),
            Detected::Vi => Some(Lang::Vi),
            Detected::Script(l) | Detected::Latin(l) => Some(l),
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
            Detected::Script(l) | Detected::Latin(l) => l.badge(),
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

fn is_thai(c: char) -> bool {
    matches!(c as u32, 0x0E01..=0x0E5B)
}

fn is_cyrillic(c: char) -> bool {
    matches!(c as u32, 0x0400..=0x04FF)
}

/// Cyrillic letters Russian does not have (Ukrainian, Belarusian, Serbian...).
const NOT_RUSSIAN: &str = "іїєґўјљњћђџ";

/// Distinctive unaccented Vietnamese chat tokens (lowercase).
const VI_SHORTHAND: &[&str] = &[
    "khong", "ko", "hok", "k0", "duoc", "dc", "roi", "chua", "nhe", "nha", "vay", "zay", "oi",
    "ae", "mn", "minh", "tui", "toi", "bn", "gi", "sao", "lam", "lm", "thui", "thoi", "giup",
    "voi", "nay", "kia", "choi", "dang", "cung", "nua", "ne", "nhau", "biet", "bik", "hieu",
    "muon", "dau", "ve", "len", "xuong", "di", "an", "ban", "cho", "dung", "duoi", "trong",
];

// Common characters written differently in the two scripts.
const TRAD_ONLY: &str = "這們個來說會對時麼後點過還頭見覺學開關問題實發體經樣應該為與讓總從給錢氣電話機車東書買賣歡嗎隊殺贏輸裝戰圖請謝裡沒幫師補藥場廣馬龍魚鳥門間長張難離邊進遠運連選換組級線紅綠藍黃單雙剛則動務區華衛壓厲號聽員園圍國塊壞聲處備復夠獎媽孫寶寵審將歲島幣帶庫棄彈強歸錄當憶懷態戀惡願戲護報擔擁擇掛揮損據擺擊斷無舊顯暫術條極槍標樹橋夢檢樓歐殘毀漢湯溝淚淺測濟濃漲溫滿滅燈靈爐熱愛牽狀獨獵豬現環療鹽監蓋盤禮種積稱穩窮筆簡糧緊約紀純練終紹結絕統繼續維編縮網羅聯聰職腦脫節蘇榮獲慮雖蠻觀規視認討訓記許論設訪證評識訴詞試誠語誤讀課誰調談負財責敗貨質貪貴費貼資賞賺賽趕躍蹤轉輪軟輕較輔輛輩達遷遲適遞邏遺郵釋針鐘鋼鑽鐵銅銀鎖錯鍵鎮鏡閃閉闖閒鬧陣階際陸險隨隱霧靜頁頂項順須顧預領頻顏風飛飯飲館驅驗騎騙鮮雞麥齊齒";
const SIMP_ONLY: &str = "这们个来说会对时么点过还头见觉学开关问题实发体经样应该为与让总从给钱气电话机车东书买卖欢吗队杀赢输装战图请谢没帮师补药场广马龙鱼鸟门间长张难离边进远运连选换组级线红绿蓝黄单双刚则动务区华卫压厉号听员园围国块坏声处备复够奖妈孙宝宠审将岁岛币带库弃弹强归录当忆怀态恋恶愿戏护报担拥择挂挥损据摆击断无旧显暂术条极枪标树桥梦检楼欧残毁汉汤沟泪浅测济浓涨温满灭灯灵炉热爱牵状独猎猪现环疗盐监盖盘礼种积称稳穷笔简粮紧约纪纯练终绍结绝统继续维编缩网罗联聪职脑脱节苏荣获虑虽蛮观规视认讨训记许论设访证评识诉词试诚语误读课谁调谈负财责败货质贪贵费贴资赏赚赛赶跃踪转轮软轻较辅辆辈达迁迟适递逻遗邮释针钟钢钻铁铜银锁错键镇镜闪闭闯闲闹阵阶际陆险随隐雾静页顶项顺须顾预领频颜风飞饭饮馆驱验骑骗鲜鸡麦齐齿";

/// The Chinese script `text` is written in, from characters only one of the
/// two uses; `None` when it has none, or as many of each.
pub fn chinese_script(text: &str) -> Option<Lang> {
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
    match trad.cmp(&simp) {
        std::cmp::Ordering::Greater => Some(Lang::ZhTw),
        std::cmp::Ordering::Less => Some(Lang::ZhCn),
        std::cmp::Ordering::Equal => None,
    }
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

/// Text in Latin letters. `accented`: it has letters outside a-z.
fn detect_latin(text: &str, accented: bool) -> Detected {
    // A combining mark (decomposed input) is only expected from Vietnamese.
    if latin::has_vi_only_letter(text) || text.chars().any(is_vi_combining) {
        return Detected::Vi;
    }
    let guess = latin::guess(text);
    let points = guess.map_or(0, |g| g.points);
    if looks_like_unaccented_vi(text) && points <= vi_shorthand_markers(text) * 2 {
        return Detected::UnknownLatin;
    }
    match guess {
        Some(g) if g.points > g.second => match g.lang {
            Lang::Vi => Detected::Vi,
            Lang::En => Detected::En,
            l => Detected::Latin(l),
        },
        // Two other languages tie (Spanish and Portuguese share many words):
        // not English, so an English reader still gets it translated.
        Some(g) if g.lang != Lang::En => Detected::UnknownLatin,
        _ if accented => Detected::UnknownLatin,
        // Plain letters no list knows ("go mid 123"): treated as English chat.
        _ => Detected::En,
    }
}

/// Detect the dominant language of `text`.
pub fn detect(text: &str) -> Detected {
    let mut hangul = 0usize;
    let mut han = 0usize;
    let mut kana = 0usize;
    let (mut thai, mut cyrillic, mut vi) = (0usize, 0usize, 0usize);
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
        } else if is_thai(c) {
            thai += 1;
        } else if is_cyrillic(c) {
            cyrillic += 1;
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
    // Chinese never has kana; Japanese nearly always does.
    if kana > 0 {
        return Detected::Script(Lang::Ja);
    }
    if han > 0 {
        return Detected::Zh(chinese_script(text).unwrap_or(Lang::ZhCn));
    }
    if thai > 0 {
        return Detected::Script(Lang::Th);
    }
    if cyrillic > 0 && cyrillic >= latin {
        let other = text.chars().flat_map(char::to_lowercase).any(|c| NOT_RUSSIAN.contains(c));
        return if other { Detected::Unknown } else { Detected::Script(Lang::Ru) };
    }
    if vi + latin + other_letters > 0 && latin + vi >= other_letters {
        return detect_latin(text, vi + other_letters > 0);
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
        assert_eq!(detect("Привіт, як справи? Її"), Detected::Unknown); // Ukrainian
        assert_eq!(detect("مرحبا"), Detected::Unknown);
    }

    #[test]
    fn languages_added_in_2026_12() {
        assert_eq!(detect("こんにちは"), Detected::Script(Lang::Ja));
        assert_eq!(detect("日本語です"), Detected::Script(Lang::Ja));
        assert_eq!(detect("ช่วยด้วย"), Detected::Script(Lang::Th));
        assert_eq!(detect("где ты? go mid"), Detected::Script(Lang::Ru));
        assert_eq!(detect("¿Dónde estás?"), Detected::Latin(Lang::Es));
        assert_eq!(detect("tolong saya, ada musuh"), Detected::Latin(Lang::Id));
    }

    /// Marks French, Spanish or Portuguese also use are not Vietnamese by
    /// themselves: these messages used to be skipped as "already Vietnamese".
    #[test]
    fn shared_accents_are_not_vietnamese() {
        for t in ["où es-tu ?", "ça va être chaud", "está aqui", "não sei", "perché no", "é meu"] {
            assert_ne!(detect(t), Detected::Vi, "{t}");
        }
        for t in ["có ai không", "tôi là ai", "không", "nhà mình", "à", "chào anh em"] {
            assert_eq!(detect(t), Detected::Vi, "{t}");
        }
    }
}
