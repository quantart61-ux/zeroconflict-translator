//! Telex -> Vietnamese, one word at a time (pure logic, no Win32).
//!
//! The typing session swallows keys, so the Windows or Unikey input method
//! never sees them: this module does the Telex part itself. It covers what chat
//! typing needs:
//! - `aa ee oo` -> â ê ô, `aw ow uw` -> ă ơ ư, `uow` -> ươ, a lone `w` -> ư;
//! - `dd` (or a later `d`, as in `did`) -> đ;
//! - tone keys `s f r x j` anywhere after a vowel, `z` clears the tone;
//! - pressing the same key again undoes it (`aaa` -> aa, `ass` -> as).
//!
//! Tones go where the classic style puts them (hòa, thủy, khỏe).
//!
//! VNI is supported too (`convert_with(Method::Vni, ..)`): digits after a
//! vowel are marks, `1-5` tones, `0` clears, `6` hat, `7` horn, `8` breve,
//! `9` đ. A digit with no vowel before it stays a digit ("15", "lv3").

/// Which keys the user types Vietnamese with.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Method {
    #[default]
    Telex,
    Vni,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tone {
    Sac,
    Huyen,
    Hoi,
    Nga,
    Nang,
}

/// Each base vowel with its sắc, huyền, hỏi, ngã, nặng forms.
const TONED: [(char, [char; 5]); 12] = [
    ('a', ['á', 'à', 'ả', 'ã', 'ạ']),
    ('ă', ['ắ', 'ằ', 'ẳ', 'ẵ', 'ặ']),
    ('â', ['ấ', 'ầ', 'ẩ', 'ẫ', 'ậ']),
    ('e', ['é', 'è', 'ẻ', 'ẽ', 'ẹ']),
    ('ê', ['ế', 'ề', 'ể', 'ễ', 'ệ']),
    ('i', ['í', 'ì', 'ỉ', 'ĩ', 'ị']),
    ('o', ['ó', 'ò', 'ỏ', 'õ', 'ọ']),
    ('ô', ['ố', 'ồ', 'ổ', 'ỗ', 'ộ']),
    ('ơ', ['ớ', 'ờ', 'ở', 'ỡ', 'ợ']),
    ('u', ['ú', 'ù', 'ủ', 'ũ', 'ụ']),
    ('ư', ['ứ', 'ừ', 'ử', 'ữ', 'ự']),
    ('y', ['ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ']),
];

type Letters = Vec<(char, bool)>;

fn tone_of(c: char) -> Option<Tone> {
    match c {
        's' => Some(Tone::Sac),
        'f' => Some(Tone::Huyen),
        'r' => Some(Tone::Hoi),
        'x' => Some(Tone::Nga),
        'j' => Some(Tone::Nang),
        _ => None,
    }
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'ă' | 'â' | 'e' | 'ê' | 'i' | 'o' | 'ô' | 'ơ' | 'u' | 'ư' | 'y')
}

/// Index range of the last run of vowels.
fn last_cluster(letters: &[(char, bool)]) -> Option<(usize, usize)> {
    let end = letters.iter().rposition(|(c, _)| is_vowel(*c))? + 1;
    let start = letters[..end].iter().rposition(|(c, _)| !is_vowel(*c)).map_or(0, |i| i + 1);
    Some((start, end))
}

/// True when `word` has the shape of one Vietnamese syllable: an initial
/// consonant, 1 to 3 vowels, and a final consonant Vietnamese allows
/// ("phở", "nghiêng"; not "nôb" from "noob").
pub fn is_syllable(word: &str) -> bool {
    const INITIALS: [&str; 27] = [
        "ngh", "ch", "gh", "gi", "kh", "ng", "nh", "ph", "qu", "th", "tr", "b", "c", "d", "g", "h", "k", "l", "m", "n", "p",
        "r", "s", "t", "v", "x", "",
    ];
    const FINALS: [&str; 9] = ["ch", "ng", "nh", "c", "m", "n", "p", "t", ""];
    let w = strip(&word.to_lowercase());
    if w.is_empty() || !w.chars().all(|c| c.is_ascii_lowercase()) {
        return false;
    }
    let vowel = |c: char| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y');
    INITIALS.iter().filter_map(|i| w.strip_prefix(i)).any(|rest| {
        let n = rest.chars().take_while(|&c| vowel(c)).count();
        (1..=3).contains(&n) && FINALS.contains(&&rest[n..])
    })
}

/// Convert one typed word (ASCII Telex) to Vietnamese. Case is kept per letter.
pub fn convert(raw: &str) -> String {
    let mut letters: Letters = Vec::new();
    let mut tone: Option<Tone> = None;
    for ch in raw.chars() {
        let upper = ch.is_uppercase();
        let lc = ch.to_lowercase().next().unwrap_or(ch);
        if letters.iter().any(|(c, _)| is_vowel(*c)) {
            if let Some(t) = tone_of(lc) {
                if tone == Some(t) {
                    tone = None;
                    letters.push((lc, upper));
                } else {
                    tone = Some(t);
                }
                continue;
            }
            if lc == 'z' && tone.is_some() {
                tone = None;
                continue;
            }
        }
        let consumed = match lc {
            'a' | 'e' | 'o' => hat(&mut letters, lc),
            'w' => horn(&mut letters, upper),
            'd' => stroke(&mut letters),
            _ => false,
        };
        if !consumed {
            letters.push((lc, upper));
        }
    }
    render(&letters, tone)
}

/// Convert one typed word with the given input method.
pub fn convert_with(method: Method, raw: &str) -> String {
    match method {
        Method::Telex => convert(raw),
        Method::Vni => convert_vni(raw),
    }
}

fn vni_tone(c: char) -> Option<Tone> {
    match c {
        '1' => Some(Tone::Sac),
        '2' => Some(Tone::Huyen),
        '3' => Some(Tone::Hoi),
        '4' => Some(Tone::Nga),
        '5' => Some(Tone::Nang),
        _ => None,
    }
}

/// Convert one typed word (ASCII VNI) to Vietnamese. Case is kept per letter.
fn convert_vni(raw: &str) -> String {
    let mut letters: Letters = Vec::new();
    let mut tone: Option<Tone> = None;
    for ch in raw.chars() {
        let upper = ch.is_uppercase();
        let lc = ch.to_lowercase().next().unwrap_or(ch);
        let has_vowel = letters.iter().any(|(c, _)| is_vowel(*c));
        let consumed = match lc {
            '1'..='5' if has_vowel => {
                let t = vni_tone(lc);
                if tone == t {
                    tone = None;
                    false
                } else {
                    tone = t;
                    true
                }
            }
            '0' if has_vowel && tone.is_some() => {
                tone = None;
                true
            }
            '6' if has_vowel => vni_hat(&mut letters),
            '7' if has_vowel => vni_horn(&mut letters),
            '8' if has_vowel => vni_breve(&mut letters),
            '9' => stroke(&mut letters),
            _ => false,
        };
        if !consumed {
            letters.push((lc, upper));
        }
    }
    render(&letters, tone)
}

/// `6`: circumflex on the last a / e / o of the last vowel run; again undoes.
fn vni_hat(letters: &mut Letters) -> bool {
    let Some((s, e)) = last_cluster(letters) else { return false };
    for i in (s..e).rev() {
        let (next, done) = match letters[i].0 {
            'a' => ('â', true),
            'e' => ('ê', true),
            'o' => ('ô', true),
            'â' => ('a', false),
            'ê' => ('e', false),
            'ô' => ('o', false),
            _ => continue,
        };
        letters[i].0 = next;
        return done;
    }
    false
}

/// `7`: horn on o and u (`uo` -> ươ); again undoes.
fn vni_horn(letters: &mut Letters) -> bool {
    let Some((s, e)) = last_cluster(letters) else { return false };
    for i in s..e.saturating_sub(1) {
        let (a, b) = (letters[i].0, letters[i + 1].0);
        if matches!(a, 'u' | 'ư') && matches!(b, 'o' | 'ô' | 'ơ') {
            if a == 'ư' && b == 'ơ' {
                letters[i].0 = 'u';
                letters[i + 1].0 = 'o';
                return false;
            }
            letters[i].0 = 'ư';
            letters[i + 1].0 = 'ơ';
            return true;
        }
    }
    for i in (s..e).rev() {
        let (next, done) = match letters[i].0 {
            'o' | 'ô' => ('ơ', true),
            'u' => ('ư', true),
            'ơ' => ('o', false),
            'ư' => ('u', false),
            _ => continue,
        };
        letters[i].0 = next;
        return done;
    }
    false
}

/// `8`: breve on a; again undoes.
fn vni_breve(letters: &mut Letters) -> bool {
    let Some((s, e)) = last_cluster(letters) else { return false };
    for i in (s..e).rev() {
        match letters[i].0 {
            'a' | 'â' => {
                letters[i].0 = 'ă';
                return true;
            }
            'ă' => {
                letters[i].0 = 'a';
                return false;
            }
            _ => {}
        }
    }
    false
}

/// `aa ee oo`: put a circumflex on the matching vowel of the last cluster.
/// Returns true when the key was used up.
fn hat(letters: &mut Letters, lc: char) -> bool {
    let hatted = match lc {
        'a' => 'â',
        'e' => 'ê',
        _ => 'ô',
    };
    let Some((s, e)) = last_cluster(letters) else { return false };
    for i in (s..e).rev() {
        if letters[i].0 == lc {
            letters[i].0 = hatted;
            return true;
        }
        if letters[i].0 == hatted {
            // Third press undoes: â + a -> aa.
            letters[i].0 = lc;
            return false;
        }
    }
    false
}

/// `w`: breve on a, horn on o and u, `uo` -> ươ, alone -> ư.
fn horn(letters: &mut Letters, upper: bool) -> bool {
    let Some((s, e)) = last_cluster(letters) else {
        letters.push(('ư', upper));
        return true;
    };
    for i in s..e.saturating_sub(1) {
        let (a, b) = (letters[i].0, letters[i + 1].0);
        if matches!(a, 'u' | 'ư') && matches!(b, 'o' | 'ô' | 'ơ') {
            if a == 'ư' && b == 'ơ' {
                letters[i].0 = 'u';
                letters[i + 1].0 = 'o';
                return false;
            }
            letters[i].0 = 'ư';
            letters[i + 1].0 = 'ơ';
            return true;
        }
    }
    for i in (s..e).rev() {
        let undone = match letters[i].0 {
            'ă' => 'a',
            'ơ' => 'o',
            'ư' => 'u',
            _ => continue,
        };
        letters[i].0 = undone;
        return false;
    }
    for (from, to) in [('a', 'ă'), ('o', 'ơ'), ('ô', 'ơ'), ('u', 'ư')] {
        if let Some(i) = (s..e).rev().find(|&i| letters[i].0 == from) {
            letters[i].0 = to;
            return true;
        }
    }
    false
}

/// `dd` or a later `d` turns a word-initial d into đ; `ddd` undoes.
fn stroke(letters: &mut Letters) -> bool {
    match letters.first().map(|l| l.0) {
        Some('d') => {
            letters[0].0 = 'đ';
            true
        }
        Some('đ') if letters.len() == 1 => {
            letters[0].0 = 'd';
            false
        }
        _ => false,
    }
}

fn tone_position(letters: &[(char, bool)]) -> Option<usize> {
    let (mut s, e) = last_cluster(letters)?;
    if e - s > 1 && s > 0 {
        let (prev, first) = (letters[s - 1].0, letters[s].0);
        // "qu" and "gi": the u / i belongs to the consonant.
        if (prev == 'q' && first == 'u') || (prev == 'g' && first == 'i') {
            s += 1;
        }
    }
    if let Some(i) = (s..e).find(|&i| letters[i].0 == 'ơ') {
        return Some(i);
    }
    if let Some(i) = (s..e).rev().find(|&i| matches!(letters[i].0, 'ă' | 'â' | 'ê' | 'ô' | 'ư')) {
        return Some(i);
    }
    Some(match e - s {
        1 => s,
        2 if e < letters.len() => s + 1,
        2 => s,
        _ => s + 1,
    })
}

fn with_tone(c: char, tone: Tone) -> char {
    TONED.iter().find(|(base, _)| *base == c).map_or(c, |(_, row)| row[tone as usize])
}

fn render(letters: &[(char, bool)], tone: Option<Tone>) -> String {
    let mut out = letters.to_vec();
    if let Some(t) = tone
        && let Some(i) = tone_position(letters)
    {
        out[i].0 = with_tone(out[i].0, t);
    }
    out.into_iter().map(|(c, up)| if up { c.to_uppercase().next().unwrap_or(c) } else { c }).collect()
}

/// The Telex keys that type `word` (the reverse of `convert`), with the tone
/// key last: "được" -> "dduwowcj". Used to delete one shown letter at a time.
pub fn to_telex(word: &str) -> String {
    let mut out = String::new();
    let mut tone_key = None;
    for c in word.chars() {
        let upper = c.is_uppercase();
        let lc = c.to_lowercase().next().unwrap_or(c);
        let (base, tone) = TONED
            .iter()
            .find_map(|(b, row)| row.iter().position(|&x| x == lc).map(|i| (*b, Some(i))))
            .unwrap_or((lc, None));
        if let Some(i) = tone {
            tone_key = Some(['s', 'f', 'r', 'x', 'j'][i]);
        }
        let keys = match base {
            'ă' => "aw".to_string(),
            'â' => "aa".to_string(),
            'ê' => "ee".to_string(),
            'ô' => "oo".to_string(),
            'ơ' => "ow".to_string(),
            'ư' => "uw".to_string(),
            'đ' => "dd".to_string(),
            other => other.to_string(),
        };
        let mut chars = keys.chars();
        if let Some(first) = chars.next() {
            if upper {
                out.extend(first.to_uppercase());
            } else {
                out.push(first);
            }
            out.extend(chars);
        }
    }
    out.extend(tone_key);
    out
}

/// The VNI keys that type `word`, with the tone key last: "được" -> "d9u7o7c5".
pub fn to_vni(word: &str) -> String {
    let mut out = String::new();
    let mut tone_key = None;
    for c in word.chars() {
        let upper = c.is_uppercase();
        let lc = c.to_lowercase().next().unwrap_or(c);
        let (base, tone) = TONED
            .iter()
            .find_map(|(b, row)| row.iter().position(|&x| x == lc).map(|i| (*b, Some(i))))
            .unwrap_or((lc, None));
        if let Some(i) = tone {
            tone_key = Some(['1', '2', '3', '4', '5'][i]);
        }
        let (letter, mark) = match base {
            'ă' => ('a', Some('8')),
            'â' => ('a', Some('6')),
            'ê' => ('e', Some('6')),
            'ô' => ('o', Some('6')),
            'ơ' => ('o', Some('7')),
            'ư' => ('u', Some('7')),
            'đ' => ('d', Some('9')),
            other => (other, None),
        };
        if upper {
            out.extend(letter.to_uppercase());
        } else {
            out.push(letter);
        }
        out.extend(mark);
    }
    out.extend(tone_key);
    out
}

/// Delete the last shown letter of a typed word, the way Unikey does: "as"
/// (á) -> "", "tooi" (tôi) -> "too" (tô). Returns the new typed keys. Falls
/// back to dropping the last key when the word cannot be re-typed exactly.
pub fn delete_last_letter(raw: &str) -> String {
    delete_last_letter_with(Method::Telex, raw)
}

/// `delete_last_letter` for either input method.
pub fn delete_last_letter_with(method: Method, raw: &str) -> String {
    let shown = convert_with(method, raw);
    let mut fallback = raw.to_string();
    fallback.pop();
    if shown == raw {
        return fallback;
    }
    let mut kept: Vec<char> = shown.chars().collect();
    kept.pop();
    let kept: String = kept.into_iter().collect();
    let keys = match method {
        Method::Telex => to_telex(&kept),
        Method::Vni => to_vni(&kept),
    };
    if convert_with(method, &keys) == kept {
        return keys;
    }
    // `kept` may not be a form the engine writes ("oá" after deleting the m
    // of "oám": the engine puts that tone on the o, "óa"). Remove the key
    // that typed the last shown letter instead, keeping the tone key, so the
    // tone moves where the engine puts it rather than vanishing.
    let chars: Vec<char> = raw.chars().collect();
    // The keys typed so far, cut short, usually show exactly `kept` (an
    // escaped tone key: "EJj" shows "Ej", which `to_telex` cannot write).
    for k in (0..chars.len()).rev() {
        let prefix: String = chars[..k].iter().collect();
        if convert_with(method, &prefix) == kept {
            return prefix;
        }
    }
    let shown_len = shown.chars().count();
    let want = strip(&kept);
    for i in (0..chars.len()).rev() {
        let candidate: String = chars.iter().enumerate().filter(|&(j, _)| j != i).map(|(_, c)| c).collect();
        let out = convert_with(method, &candidate);
        if out.chars().count() + 1 == shown_len && strip(&out) == want {
            return candidate;
        }
    }
    // Keys no syllable explains (mixed tone keys and case): drop keys from
    // the end until at least one shown letter is gone, so Backspace always
    // makes progress.
    let mut keys = raw.to_string();
    while keys.pop().is_some() && convert_with(method, &keys).chars().count() >= shown_len {}
    keys
}

/// Lower-case and remove every Vietnamese mark (đ -> d), for matching text
/// typed without diacritics.
pub fn strip(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| {
            let base = TONED.iter().find(|(_, row)| row.contains(&c)).map_or(c, |(b, _)| *b);
            match base {
                'ă' | 'â' => 'a',
                'ê' => 'e',
                'ô' | 'ơ' => 'o',
                'ư' => 'u',
                'đ' => 'd',
                x => x,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syllable_shapes() {
        for w in ["phở", "nghiêng", "đi", "rừng", "khuya", "gì", "quốc", "anh", "ước"] {
            assert!(is_syllable(w), "{w}");
        }
        for w in ["nôb", "xyzw", "str", "", "a1", "gg"] {
            assert!(!is_syllable(w), "{w}");
        }
    }

    fn check(pairs: &[(&str, &str)]) {
        for (typed, want) in pairs {
            assert_eq!(convert(typed), *want, "typed {typed:?}");
        }
    }

    #[test]
    fn hats_horns_and_stroke() {
        check(&[
            ("ddi", "đi"),
            ("did", "đi"),
            ("rwngf", "rừng"),
            ("ruwngf", "rừng"),
            ("tooi", "tôi"),
            ("leen", "lên"),
            ("trawng", "trăng"),
            ("dduwowcj", "được"),
            ("nguwowif", "người"),
            ("thuongw", "thương"),
            ("nhw", "như"),
            ("tana", "tân"),
        ]);
    }

    #[test]
    fn tone_placement() {
        check(&[
            ("hoaf", "hòa"),
            ("hoangf", "hoàng"),
            ("thuyr", "thủy"),
            ("khoer", "khỏe"),
            ("quas", "quá"),
            ("gif", "gì"),
            ("giowf", "giờ"),
            ("giuwax", "giữa"),
            ("cuwus", "cứu"),
            ("vowis", "với"),
            ("maus", "máu"),
            ("laij", "lại"),
            ("ddooij", "đội"),
            ("nhieeuf", "nhiều"),
            ("tuyeetj", "tuyệt"),
            ("xuoongs", "xuống"),
            ("guwir", "gửi"),
            ("muwas", "mứa"),
        ]);
    }

    #[test]
    fn undo_and_plain_words() {
        check(&[
            ("aaa", "aa"),
            ("ass", "as"),
            ("ddd", "dd"),
            ("asz", "a"),
            ("gg", "gg"),
            ("mid", "mid"),
            ("s", "s"),
            ("j", "j"),
            ("Ddi", "Đi"),
            ("TOOI", "TÔI"),
        ]);
    }

    #[test]
    fn to_telex_round_trips() {
        for w in ["được", "người", "giữa", "rừng", "Đi", "tôi", "hòa", "khỏe", "cứu", "nhiều", "ừm"] {
            assert_eq!(convert(&to_telex(w)), w, "word {w:?}");
        }
        assert_eq!(to_telex("được"), "dduwowcj");
    }

    #[test]
    fn backspace_deletes_a_whole_shown_letter() {
        assert_eq!(delete_last_letter("as"), "", "á goes in one press");
        assert_eq!(delete_last_letter("tooi"), "too");
        assert_eq!(convert(&delete_last_letter("rwngf")), "rừn");
        assert_eq!(convert(&delete_last_letter("dduwowcj")), "đượ");
        assert_eq!(delete_last_letter("hello"), "hell");
        assert_eq!(delete_last_letter("x"), "");
        // Found by the property tests. The tone survives and moves where the
        // engine puts it ("oám" -> "óa", never "oam"); an escaped tone key
        // stays a letter ("EjƯ" -> "Ej").
        assert_eq!(convert(&delete_last_letter("oams")), "óa");
        assert_eq!(convert_with(Method::Vni, &delete_last_letter_with(Method::Vni, "oam1")), "óa");
        assert_eq!(convert(&delete_last_letter("EJjUw")), "Ej");
    }

    #[test]
    fn vni_words() {
        for (typed, want) in [
            ("to6i", "tôi"),
            ("d9i", "đi"),
            ("ru7ng2", "rừng"),
            ("d9u7o7c5", "được"),
            ("duoc75", "dược"),
            ("ngu7o7i2", "người"),
            ("nguoi72", "người"),
            ("cu7a", "cưa"),
            ("tra8ng", "trăng"),
            ("hoa2", "hòa"),
            ("thuy3", "thủy"),
            ("qua1", "quá"),
            ("gi2", "gì"),
            ("nhie6u2", "nhiều"),
            ("tie61ng", "tiếng"),
            ("pho73", "phở"),
            ("D9i", "Đi"),
            ("TO6I", "TÔI"),
        ] {
            assert_eq!(convert_with(Method::Vni, typed), want, "typed {typed:?}");
        }
    }

    #[test]
    fn vni_digits_without_a_vowel_stay_digits() {
        for (typed, want) in [("15", "15"), ("lv3", "lv3"), ("2", "2"), ("a11", "a1"), ("a66", "a6"), ("a10", "a")] {
            assert_eq!(convert_with(Method::Vni, typed), want, "typed {typed:?}");
        }
    }

    #[test]
    fn vni_round_trips_and_backspace() {
        for w in ["được", "người", "giữa", "rừng", "Đi", "tôi", "hòa", "khỏe", "cứu", "nhiều", "trăng"] {
            assert_eq!(convert_with(Method::Vni, &to_vni(w)), w, "word {w:?}");
        }
        assert_eq!(delete_last_letter_with(Method::Vni, "a1"), "");
        assert_eq!(delete_last_letter_with(Method::Vni, "to6i"), "to6");
        assert_eq!(convert_with(Method::Vni, &delete_last_letter_with(Method::Vni, "d9u7o7c5")), "đượ");
        assert_eq!(delete_last_letter_with(Method::Vni, "15"), "1");
    }

    #[test]
    fn strip_removes_all_marks() {
        assert_eq!(strip("Đi rừng được người"), "di rung duoc nguoi");
        assert_eq!(strip("mid"), "mid");
    }
}
