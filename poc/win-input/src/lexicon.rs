//! Built-in Vietnamese -> English game-chat lexicon (pure data + lookup).
//!
//! Keys are lower-case, single-spaced, precomposed Unicode, classic tone style
//! (hòa, thủy). A key can also be teen-code or an English game word typed as
//! is ("ko", "dc", "gg", "farm"). An empty value is a particle that is dropped
//! ("nhé", "nha", "ạ"). When two keys look the same without diacritics, the
//! one listed first wins for text typed without diacritics, so the more common
//! chat meaning comes first ("tôi" before "tới", "mất" before "mắt").

use crate::telex::strip;
use std::collections::HashMap;
use std::sync::OnceLock;

pub const ENTRIES: &[(&str, &str)] = &[
    // --- people ---
    ("tôi", "I"),
    ("mình", "I"),
    ("tao", "I"),
    ("tớ", "I"),
    ("t", "I"),
    ("mk", "I"),
    ("bạn", "you"),
    ("bn", "you"),
    ("mày", "you"),
    ("cậu", "you"),
    ("chúng ta", "we"),
    ("chúng mình", "we"),
    ("tụi mình", "we"),
    ("bọn mình", "we"),
    ("team mình", "our team"),
    ("anh em", "guys"),
    ("ae", "guys"),
    ("mọi người", "everyone"),
    ("mn", "everyone"),
    ("họ", "they"),
    ("nó", "they"),
    ("tụi nó", "they"),
    ("bọn nó", "they"),
    ("địch", "enemy"),
    ("team địch", "enemy team"),
    ("đồng đội", "teammate"),
    ("team", "team"),
    ("đội", "team"),
    ("người", "people"),
    // --- moving ---
    ("đi", "go"),
    ("đến", "come"),
    ("tới", "come"),
    ("lại đây", "come here"),
    ("qua đây", "come here"),
    ("tới đây", "come here"),
    ("về", "back"),
    ("về nhà", "recall"),
    ("rút", "back off"),
    ("rút lui", "retreat"),
    ("lùi", "back off"),
    ("lùi lại", "back off"),
    ("chạy", "run"),
    ("chạy đi", "run"),
    ("đợi", "wait"),
    ("chờ", "wait"),
    ("đợi tôi", "wait for me"),
    ("chờ tôi", "wait for me"),
    ("đợi mình", "wait for me"),
    ("chờ mình", "wait for me"),
    ("theo", "follow"),
    ("theo tôi", "follow me"),
    ("theo mình", "follow me"),
    ("đuổi", "chase"),
    ("đừng đuổi", "don't chase"),
    ("trốn", "hide"),
    ("nấp", "hide"),
    ("né", "dodge"),
    ("lên", "up"),
    ("xuống", "down"),
    ("trái", "left"),
    ("phải", "right"),
    ("bên trái", "left side"),
    ("bên phải", "right side"),
    ("bên kia", "other side"),
    ("phía sau", "behind"),
    ("sau lưng", "behind"),
    // --- fighting ---
    ("giúp", "help"),
    ("cứu", "help"),
    ("cứu với", "help"),
    ("cứu tôi", "help me"),
    ("giúp tôi", "help me"),
    ("cứu mình", "help me"),
    ("giúp mình", "help me"),
    ("giết", "kill"),
    ("hạ", "kill"),
    ("chết", "dead"),
    ("chết rồi", "dead"),
    ("đánh", "fight"),
    ("đánh nhau", "fight"),
    ("giao tranh", "teamfight"),
    ("combat", "fight"),
    ("gank", "gank"),
    ("bắt lẻ", "pick off"),
    ("ăn", "take"),
    ("lấy", "take"),
    ("đẩy", "push"),
    ("đẩy lẻ", "split push"),
    ("đẩy trụ", "push tower"),
    ("phá", "destroy"),
    ("phá trụ", "take tower"),
    ("thủ", "defend"),
    ("thủ nhà", "defend base"),
    ("bảo vệ", "protect"),
    ("gom", "group"),
    ("gom lại", "group up"),
    ("tập trung", "focus"),
    ("bắn", "shoot"),
    ("cắm mắt", "ward"),
    ("soi", "check"),
    ("mua", "buy"),
    ("lên đồ", "build items"),
    ("hồi máu", "heal"),
    ("cướp", "steal"),
    ("cướp mạng", "ks"),
    ("ks", "ks"),
    ("farm", "farm"),
    ("feed", "feeding"),
    ("chơi", "play"),
    ("thắng", "win"),
    ("thua", "lose"),
    ("đầu hàng", "surrender"),
    ("ff", "ff"),
    ("afk", "afk"),
    ("cẩn thận", "careful"),
    ("coi chừng", "watch out"),
    ("nhìn", "look"),
    ("xem", "look"),
    ("biết", "know"),
    ("bt", "know"),
    ("hiểu", "understand"),
    ("làm", "do"),
    ("cần", "need"),
    ("muốn", "want"),
    ("có", "have"),
    ("bị", "got"),
    ("mất", "lost"),
    ("dừng", "stop"),
    ("dừng lại", "stop"),
    ("thôi", "stop"),
    ("đừng", "don't"),
    ("không được", "can't"),
    ("cho tôi", "give me"),
    ("cho mình", "give me"),
    // --- the map and the game ---
    ("rừng", "jungle"),
    ("đường giữa", "mid"),
    ("giữa", "mid"),
    ("đường trên", "top"),
    ("đường dưới", "bot"),
    ("mid", "mid"),
    ("top", "top"),
    ("bot", "bot"),
    ("trụ", "tower"),
    ("nhà", "base"),
    ("nhà chính", "nexus"),
    ("lính", "minions"),
    ("rồng", "dragon"),
    ("baron", "baron"),
    ("bùa", "buff"),
    ("bùa xanh", "blue buff"),
    ("bùa đỏ", "red buff"),
    ("mắt", "ward"),
    ("máu", "HP"),
    ("năng lượng", "mana"),
    ("mana", "mana"),
    ("chiêu", "skill"),
    ("chiêu cuối", "ult"),
    ("ulti", "ult"),
    ("ult", "ult"),
    ("tốc biến", "flash"),
    ("flash", "flash"),
    ("hồi chiêu", "cooldown"),
    ("trang bị", "items"),
    ("đồ", "items"),
    ("vàng", "gold"),
    ("tiền", "gold"),
    ("cấp", "level"),
    ("tướng", "champ"),
    ("xạ thủ", "ADC"),
    ("ad", "AD"),
    ("ap", "AP"),
    ("hỗ trợ", "support"),
    ("sp", "support"),
    ("pháp sư", "mage"),
    ("đỡ đòn", "tank"),
    ("tank", "tank"),
    ("sát thủ", "assassin"),
    ("bụi", "bush"),
    ("bụi cỏ", "bush"),
    ("sông", "river"),
    ("trận", "game"),
    ("ván", "game"),
    ("trận này", "this game"),
    ("bản đồ", "map"),
    ("map", "map"),
    ("súng", "gun"),
    ("đạn", "ammo"),
    ("lựu đạn", "grenade"),
    ("bom", "bomb"),
    ("cài bom", "plant"),
    ("gỡ bom", "defuse"),
    // --- state ---
    ("nguy hiểm", "danger"),
    ("an toàn", "safe"),
    ("mất tích", "missing"),
    ("mất dấu", "missing"),
    ("miss", "missing"),
    ("ít máu", "low HP"),
    ("yếu máu", "low HP"),
    ("hết máu", "no HP"),
    ("hết mana", "no mana"),
    ("hết tiền", "no gold"),
    ("hết", "out of"),
    ("còn", "still have"),
    ("nhanh", "fast"),
    ("nhanh lên", "hurry"),
    ("lẹ", "quick"),
    ("lẹ lên", "hurry"),
    ("chậm", "slow"),
    ("mạnh", "strong"),
    ("yếu", "weak"),
    ("ngon", "nice"),
    ("hay", "nice"),
    ("đẹp", "nice"),
    ("đỉnh", "insane"),
    ("gà", "noob"),
    ("noob", "noob"),
    ("toang", "we're done"),
    ("xong", "done"),
    ("xong rồi", "done"),
    ("sẵn sàng", "ready"),
    ("sẵn", "ready"),
    ("rdy", "ready"),
    ("đủ", "enough"),
    ("chưa", "not yet"),
    ("rồi", "already"),
    ("r", "already"),
    ("lại", "again"),
    ("nữa", "more"),
    ("cũng", "also"),
    ("cx", "also"),
    ("tất cả", "all"),
    // --- where, when, what ---
    ("ở", "at"),
    ("đây", "here"),
    ("ở đây", "here"),
    ("đó", "there"),
    ("ở đó", "there"),
    ("kia", "there"),
    ("đâu", "where"),
    ("ở đâu", "where"),
    ("gì", "what"),
    ("j", "what"),
    ("sao", "why"),
    ("tại sao", "why"),
    ("ai", "who"),
    ("bao nhiêu", "how many"),
    ("mấy", "how many"),
    ("khi nào", "when"),
    ("bây giờ", "now"),
    ("giờ", "now"),
    ("bh", "now"),
    ("ngay", "now"),
    ("liền", "now"),
    ("sau", "later"),
    ("lát nữa", "later"),
    ("trước", "first"),
    ("phút", "min"),
    ("giây", "sec"),
    ("một", "one"),
    ("hai", "two"),
    ("ba", "three"),
    ("bốn", "four"),
    ("năm", "five"),
    // --- linking words ---
    ("với", "with"),
    ("vs", "with"),
    ("và", "and"),
    ("hoặc", "or"),
    ("nhưng", "but"),
    ("vì", "because"),
    ("cho", "for"),
    // --- yes, no, manners ---
    ("không", "no"),
    ("ko", "no"),
    ("k", "no"),
    ("hông", "no"),
    ("hok", "no"),
    ("được", "ok"),
    ("đc", "ok"),
    ("dc", "ok"),
    ("ok", "ok"),
    ("oke", "ok"),
    ("ừ", "yeah"),
    ("uh", "yeah"),
    ("ừm", "yeah"),
    ("vâng", "yes"),
    ("dạ", "yes"),
    ("xin lỗi", "sorry"),
    ("sorry", "sorry"),
    ("sr", "sorry"),
    ("cảm ơn", "thanks"),
    ("cám ơn", "thanks"),
    ("thanks", "thanks"),
    ("tks", "thanks"),
    ("gg", "gg"),
    ("wp", "wp"),
    ("gl", "gl"),
    ("hf", "hf"),
    ("chào", "hi"),
    ("hello", "hello"),
    ("hi", "hi"),
    ("lol", "lol"),
    ("haha", "haha"),
    ("hihi", "haha"),
    ("kk", "haha"),
    ("kkk", "haha"),
    ("vui", "fun"),
    ("mệt", "tired"),
    ("good", "good"),
    ("nice", "nice"),
    // --- particles: dropped ---
    ("nhé", ""),
    ("nha", ""),
    ("nhe", ""),
    ("à", ""),
    ("ạ", ""),
    ("ơi", ""),
    ("nè", ""),
    ("đấy", ""),
    ("vậy", ""),
    ("z", ""),
];

struct Maps {
    exact: HashMap<&'static str, &'static str>,
    loose: HashMap<String, &'static str>,
}

fn maps() -> &'static Maps {
    static MAPS: OnceLock<Maps> = OnceLock::new();
    MAPS.get_or_init(|| {
        let mut exact = HashMap::new();
        let mut loose = HashMap::new();
        for (k, v) in ENTRIES {
            exact.entry(*k).or_insert(*v);
            loose.entry(strip(k)).or_insert(*v);
        }
        Maps { exact, loose }
    })
}

/// Exact match on a lower-case, single-spaced key.
pub fn exact(key: &str) -> Option<&'static str> {
    maps().exact.get(key).copied()
}

/// Match ignoring every diacritic.
pub fn loose(key: &str) -> Option<&'static str> {
    maps().loose.get(&strip(key)).copied()
}

/// Longest key, in words.
pub const MAX_WORDS: usize = 3;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_clean_and_unique() {
        let mut seen = std::collections::HashSet::new();
        for (k, _) in ENTRIES {
            assert_eq!(*k, k.to_lowercase(), "key {k:?} must be lower-case");
            assert_eq!(k.split(' ').filter(|w| !w.is_empty()).count(), k.split(' ').count(), "key {k:?} spacing");
            assert!(k.split(' ').count() <= MAX_WORDS, "key {k:?} is longer than MAX_WORDS");
            assert!(seen.insert(*k), "duplicate key {k:?}");
        }
    }

    #[test]
    fn exact_and_loose() {
        assert_eq!(exact("rừng"), Some("jungle"));
        assert_eq!(loose("rung"), Some("jungle"));
        assert_eq!(loose("toi"), Some("I"), "tôi wins over tới");
        assert_eq!(loose("di"), Some("go"));
        assert_eq!(exact("nhé"), Some(""));
        assert_eq!(exact("unknownword"), None);
    }
}
