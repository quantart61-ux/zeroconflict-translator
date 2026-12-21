//! Pure rules for one-shot screen-region translation (see `input_source.rs`).
//!
//! The user picks a region once (a game's chat box). Each press of the hotkey
//! captures that region ONCE, Windows OCR reads it, and the text goes through
//! the same inbound pipeline as a double copy. Nothing here touches Windows.

use super::lang::Lang;
use serde::{Deserialize, Serialize};

/// A screen rectangle in physical pixels (virtual-desktop coordinates).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenRegion {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Smallest region worth reading (one short line of chat).
pub const MIN_W: i32 = 40;
pub const MIN_H: i32 = 14;
/// Largest region: a whole 4K screen.
pub const MAX_W: i32 = 3840;
pub const MAX_H: i32 = 2160;

impl ScreenRegion {
    /// `None` if too small to hold text; very large regions are clipped.
    pub fn normalized(self) -> Option<ScreenRegion> {
        if self.w < MIN_W || self.h < MIN_H {
            return None;
        }
        Some(ScreenRegion { w: self.w.min(MAX_W), h: self.h.min(MAX_H), ..self })
    }

    /// A box drawn in a window at `origin` (physical px) with DPI `scale`,
    /// given in that window's CSS px.
    pub fn from_css(origin: (i32, i32), scale: f64, x: f64, y: f64, w: f64, h: f64) -> Option<ScreenRegion> {
        let s = if scale.is_finite() && scale > 0.0 { scale.clamp(0.5, 5.0) } else { 1.0 };
        let vals = [x, y, w, h];
        if vals.iter().any(|v| !v.is_finite()) {
            return None;
        }
        // A box drawn right-to-left or bottom-up has a negative size.
        let (x, w) = if w < 0.0 { (x + w, -w) } else { (x, w) };
        let (y, h) = if h < 0.0 { (y + h, -h) } else { (y, h) };
        ScreenRegion {
            x: origin.0 + (x * s).round() as i32,
            y: origin.1 + (y * s).round() as i32,
            w: (w * s).round() as i32,
            h: (h * s).round() as i32,
        }
        .normalized()
    }
}

/// Upscale factor for OCR: small game fonts read much better at 2x, as long as
/// the result stays under the engine's size limit (`max_dim`, about 2600 px).
pub fn ocr_scale(region: &ScreenRegion, max_dim: u32) -> u32 {
    let longest = region.w.max(region.h).max(1) as u32;
    if longest * 2 <= max_dim { 2 } else { 1 }
}

fn is_cjk(c: char) -> bool {
    matches!(c,
        '\u{3000}'..='\u{303F}' // CJK punctuation
        | '\u{3040}'..='\u{30FF}' // kana
        | '\u{3400}'..='\u{4DBF}'
        | '\u{4E00}'..='\u{9FFF}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{FF00}'..='\u{FFEF}') // full-width forms
}

/// Windows OCR puts a space between every Chinese character. Remove spaces that
/// sit between two CJK characters; keep them elsewhere (Korean and Latin words
/// are separated by real spaces).
pub fn clean_ocr_line(line: &str) -> String {
    let chars: Vec<char> = line.trim().chars().collect();
    let mut out = String::with_capacity(line.len());
    for (i, &c) in chars.iter().enumerate() {
        if c == ' ' {
            let prev = out.chars().last();
            let next = chars[i + 1..].iter().find(|&&n| n != ' ').copied();
            if prev.is_some_and(is_cjk) && next.is_some_and(is_cjk) {
                continue;
            }
            if prev == Some(' ') {
                continue;
            }
        }
        out.push(c);
    }
    out
}

/// The newest chat is at the bottom: keep the last lines that fit in `max_chars`
/// (newlines included). A single last line longer than that keeps its end.
pub fn tail_within(lines: &[String], max_chars: usize) -> String {
    let mut kept: Vec<&str> = Vec::new();
    let mut total = 0usize;
    for line in lines.iter().rev().map(|l| l.trim()).filter(|l| !l.is_empty()) {
        let len = line.chars().count() + usize::from(!kept.is_empty());
        if total + len > max_chars {
            if kept.is_empty() {
                let n = line.chars().count();
                return line.chars().skip(n.saturating_sub(max_chars)).collect();
            }
            break;
        }
        total += len;
        kept.push(line);
    }
    kept.reverse();
    kept.join("\n")
}

/// Single strokes and enclosures that real chat does not use as words. A Chinese
/// OCR engine returns runs of them when it is given Hangul or Latin letters.
fn is_loose_stroke(c: char) -> bool {
    "丨丶丿亅亠冂冖冫凵勹匚卜卩厶囗夂宀屮彐彡彳攵".contains(c)
}

/// How well an OCR engine for `lang` seems to have read `text`: characters of
/// its own script count double, Latin letters (all engines read them) once.
/// Loose strokes count nothing. The engine with the highest score wins.
pub fn ocr_score(text: &str, lang: Lang) -> usize {
    text.chars()
        .map(|c| {
            let own = match lang {
                Lang::ZhCn | Lang::ZhTw => {
                    (('\u{4E00}'..='\u{9FFF}').contains(&c) || ('\u{3400}'..='\u{4DBF}').contains(&c)) && !is_loose_stroke(c)
                }
                Lang::Ko => ('\u{AC00}'..='\u{D7AF}').contains(&c),
                Lang::Vi => "ăâđêôơưàảãáạằẳẵắặầẩẫấậèẻẽéẹềểễếệìỉĩíịòỏõóọồổỗốộờởỡớợùủũúụừửữứựỳỷỹýỵ"
                    .contains(c.to_lowercase().next().unwrap_or(c)),
                Lang::En => false,
            };
            if own {
                2
            } else if c.is_ascii_alphabetic() {
                1
            } else {
                0
            }
        })
        .sum()
}

/// OCR languages to try when reading text in a foreign language: every
/// installed one except the user's own (that one is never translated).
pub fn ocr_candidates(installed: &[Lang], native: Lang) -> Vec<Lang> {
    let mut v: Vec<Lang> = installed.iter().copied().filter(|&l| l != native).collect();
    if v.is_empty() {
        v = installed.to_vec();
    }
    v.dedup();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_box_becomes_physical_region() {
        let r = ScreenRegion::from_css((1920, 0), 2.0, 10.0, 600.0, 300.0, 120.0).unwrap();
        assert_eq!(r, ScreenRegion { x: 1940, y: 1200, w: 600, h: 240 });
        // Drawn from bottom-right to top-left.
        let r = ScreenRegion::from_css((0, 0), 1.0, 310.0, 720.0, -300.0, -120.0).unwrap();
        assert_eq!(r, ScreenRegion { x: 10, y: 600, w: 300, h: 120 });
    }

    #[test]
    fn tiny_or_broken_boxes_are_rejected() {
        assert_eq!(ScreenRegion::from_css((0, 0), 1.0, 0.0, 0.0, 5.0, 5.0), None);
        assert_eq!(ScreenRegion::from_css((0, 0), 1.0, f64::NAN, 0.0, 300.0, 100.0), None);
        let big = ScreenRegion { x: 0, y: 0, w: 9000, h: 9000 }.normalized().unwrap();
        assert_eq!((big.w, big.h), (MAX_W, MAX_H));
    }

    #[test]
    fn small_regions_are_upscaled() {
        assert_eq!(ocr_scale(&ScreenRegion { x: 0, y: 0, w: 1100, h: 560 }, 2600), 2);
        assert_eq!(ocr_scale(&ScreenRegion { x: 0, y: 0, w: 1400, h: 560 }, 2600), 1);
    }

    #[test]
    fn chinese_spaces_removed_others_kept() {
        assert_eq!(clean_ocr_line(" 今 晚 八 点 打 副 本 ， 坦 克 先 拉 怪 "), "今晚八点打副本，坦克先拉怪");
        assert_eq!(clean_ocr_line("[Guild] 小 雪 : 你 好"), "[Guild] 小雪 : 你好");
        assert_eq!(clean_ocr_line("내일  오후 3시에 봐요"), "내일 오후 3시에 봐요");
        assert_eq!(clean_ocr_line("need 1 more dps"), "need 1 more dps");
    }

    #[test]
    fn keeps_newest_lines_within_limit() {
        let lines: Vec<String> = ["old line one", "", "middle", "newest"].iter().map(|s| s.to_string()).collect();
        assert_eq!(tail_within(&lines, 100), "old line one\nmiddle\nnewest");
        assert_eq!(tail_within(&lines, 14), "middle\nnewest");
        assert_eq!(tail_within(&lines, 3), "est");
        assert_eq!(tail_within(&[], 10), "");
    }

    #[test]
    fn best_engine_wins() {
        let zh = "今晚八点打副本";
        assert!(ocr_score(zh, Lang::ZhCn) > ocr_score("Ji wan ba", Lang::En));
        let ko = "내일 오후 3시에 봐요";
        assert!(ocr_score(ko, Lang::Ko) > ocr_score("LH9 2* 3AlOil", Lang::En));
        // Mixed chat: the Chinese engine reads both scripts.
        assert!(ocr_score("ok 我们走", Lang::ZhCn) > ocr_score("ok", Lang::En));
    }

    #[test]
    fn never_ocr_in_the_users_own_language_unless_only_one() {
        assert_eq!(ocr_candidates(&[Lang::En, Lang::ZhCn], Lang::En), vec![Lang::ZhCn]);
        assert_eq!(ocr_candidates(&[Lang::En], Lang::En), vec![Lang::En]);
    }

    /// Real readings of the same image by two Windows OCR engines.
    #[test]
    fn chinese_engine_does_not_win_on_korean_text() {
        let korean = ocr_score("가장 가까운 기자역이 어디예요", Lang::Ko);
        assert!(korean > ocr_score("丿卜丿卜丿丿卜丿因巪 0 丨匚围阻", Lang::ZhCn));
        assert!(korean > ocr_score("丿卜丿卜丿丿卜丿然卜巪匚围阻", Lang::ZhCn));
        assert!(ocr_score("지금 가요", Lang::Ko) > ocr_score("彐彐彐利丿卜豆", Lang::ZhCn));
        // Everyday characters that look like radicals still count.
        assert_eq!(ocr_score("工厂在广州", Lang::ZhCn), 10);
    }
}
