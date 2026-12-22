//! Light grammar for the fast tier (design D6): a few word-order and
//! word-form rules on top of the word-by-word lexicon match, so common chat
//! sentences come out as English a player reads at a glance. Pure logic, runs
//! on every key press, no allocation beyond the touched words.
//!
//! The rules work inside one clause (punctuation ends a clause) and only on
//! tagged lexicon words; unknown words and numbers block every pattern, so a
//! rule never guesses across a word it does not know.
//!
//! | Vietnamese | Rule | English |
//! |---|---|---|
//! | máu thấp | thing + attribute: swap | low HP |
//! | đồ của tôi, đồ tôi | owner after the thing | my items |
//! | giết nó, đi với tôi | pronoun after a verb or với/cho | kill them, go with me |
//! | nó đang đến | đang + verb | they're coming |
//! | tôi mệt | pronoun + state | I'm tired |
//! | tôi không đi, không an toàn | không + verb / state | I don't go, not safe |
//! | chưa xong, xong chưa | chưa | not done yet, done yet? |
//! | đi không, có đi không | final không: question | go? |
//! | địch ở đâu, mày đâu | X + đâu | where is enemy?, where are you? |
//! | sao vậy | question word | why? |
//! | cứu tôi với | final với / cho: plea | help me |

use crate::lexicon::Tag;
use std::ops::Range;

/// One matched word or phrase, in sentence order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    /// The English text; empty for a dropped particle.
    pub en: String,
    /// Word class from the lexicon; `None` for unknown words and numbers.
    pub tag: Option<Tag>,
    /// Punctuation before and after the word, as typed.
    pub lead: String,
    pub trail: String,
}

impl Unit {
    /// A unit the grammar can see: dropped particles are skipped over.
    fn counts(&self) -> bool {
        !(self.en.is_empty() && self.tag.is_none())
    }
}

/// Apply every rule, clause by clause. Returns, for each unit, whether a rule
/// accounted for it: the rule matched it as part of a complete pattern (verb +
/// object, không + verb, thing + attribute...). `translate` uses this to tell
/// a verified sentence from words that were only put side by side.
pub fn apply(units: &mut [Unit]) -> Vec<bool> {
    let mut covered = vec![false; units.len()];
    for range in clauses(units) {
        clause(units, range, &mut covered);
    }
    covered
}

/// Clauses of the sentence: punctuation ends a clause.
pub fn clauses(units: &[Unit]) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    for i in 0..units.len() {
        let next_lead = units.get(i + 1).is_some_and(|u| !u.lead.is_empty());
        if !units[i].trail.is_empty() || next_lead || i + 1 == units.len() {
            out.push(start..i + 1);
            start = i + 1;
        }
    }
    out
}

fn clause(u: &mut [Unit], range: Range<usize>, covered: &mut [bool]) {
    let idx: Vec<usize> = range.clone().filter(|&i| u[i].counts()).collect();
    let n = idx.len();
    if n == 0 {
        return;
    }
    let mut t: Vec<Option<Tag>> = idx.iter().map(|&i| u[i].tag).collect();
    let tag = |t: &[Option<Tag>], k: usize| t.get(k).copied().flatten();
    let is = |t: &[Option<Tag>], k: usize, want: &[Tag]| tag(t, k).is_some_and(|x| want.contains(&x));
    let mut question = false;
    // Positions (in `idx`) a rule accounted for, and the rule heads that may
    // take a subject in front of them ("tôi không đi", "nó đang đến").
    let mut cov = vec![false; n];
    let mut takes_subject = vec![false; n];
    let mark = |cov: &mut Vec<bool>, ks: &[usize]| {
        for &k in ks {
            if k < n {
                cov[k] = true;
            }
        }
    };

    // 1. Thing + attribute -> attribute + thing ("máu thấp" -> "low HP"),
    //    unless another thing follows ("máu thấp" is a phrase, "lính nhiều
    //    rồng" is not).
    for k in 0..n.saturating_sub(1) {
        if is(&t, k, &[Tag::N]) && is(&t, k + 1, &[Tag::A]) && !is(&t, k + 2, &[Tag::N]) {
            let (a, b) = (idx[k], idx[k + 1]);
            let first = std::mem::take(&mut u[a].en);
            u[a].en = std::mem::replace(&mut u[b].en, first);
            t.swap(k, k + 1);
            mark(&mut cov, &[k, k + 1]);
        }
    }

    // 2. Possession: thing (của) owner -> owner's thing.
    for k in 0..n {
        if !is(&t, k, &[Tag::N, Tag::Who]) {
            continue;
        }
        let owner = if is(&t, k + 1, &[Tag::Of]) && is(&t, k + 2, &[Tag::Pro, Tag::Who]) {
            Some(k + 2)
        } else if is(&t, k + 1, &[Tag::Pro]) && matches!(u[idx[k + 1]].en.as_str(), "I" | "you" | "we") {
            // Without của only for I / you / we: "nhà mình" is "my base".
            Some(k + 1)
        } else {
            None
        };
        if let Some(o) = owner {
            let poss = possessive(&u[idx[o]].en, tag(&t, o) == Some(Tag::Pro));
            u[idx[k]].en = format!("{poss} {}", u[idx[k]].en);
            for j in k + 1..=o {
                u[idx[j]].en.clear();
                t[j] = None;
            }
            mark(&mut cov, &(k..=o).collect::<Vec<_>>());
        }
    }

    // 3. Pronoun after a verb or với / cho takes its object form.
    for k in 1..n {
        if is(&t, k, &[Tag::Pro]) && is(&t, k - 1, &[Tag::V, Tag::Prep]) {
            u[idx[k]].en = object(&u[idx[k]].en).to_string();
            mark(&mut cov, &[k - 1, k]);
            // "đi với tôi": the verb before với / cho belongs to the pattern.
            if k >= 2 && is(&t, k - 1, &[Tag::Prep]) && is(&t, k - 2, &[Tag::V]) {
                mark(&mut cov, &[k - 2]);
            }
        }
    }

    // 4. đang + verb -> -ing; a pronoun before it gets "'m / 're".
    for k in 0..n {
        if !is(&t, k, &[Tag::Prog]) {
            continue;
        }
        u[idx[k]].en.clear();
        if is(&t, k + 1, &[Tag::V]) {
            u[idx[k + 1]].en = ing(&u[idx[k + 1]].en);
            mark(&mut cov, &[k, k + 1]);
            takes_subject[k] = true;
        }
        if k > 0 && is(&t, k - 1, &[Tag::Pro]) && is(&t, k + 1, &[Tag::V, Tag::St, Tag::A]) {
            u[idx[k - 1]].en = contracted(&u[idx[k - 1]].en);
            mark(&mut cov, &[k - 1, k, k + 1]);
        }
    }

    // 5. Pronoun + state (or + không + state): "I'm tired", "I'm not ready".
    for k in 0..n {
        let state_next = is(&t, k + 1, &[Tag::St, Tag::A])
            || (is(&t, k + 1, &[Tag::Neg]) && is(&t, k + 2, &[Tag::St, Tag::A]));
        if is(&t, k, &[Tag::Pro]) && state_next {
            u[idx[k]].en = contracted(&u[idx[k]].en);
            let last = if is(&t, k + 1, &[Tag::Neg]) { k + 2 } else { k + 1 };
            mark(&mut cov, &(k..=last).collect::<Vec<_>>());
        }
    }

    // 6. không / chưa.
    for k in 0..n {
        let last = k + 1 == n && k > 0;
        match tag(&t, k) {
            Some(Tag::Neg) if last => {
                // "đi không" -> "go?"; "có đi không" drops the "có" too.
                u[idx[k]].en.clear();
                question = true;
                mark(&mut cov, &[k - 1, k]);
                let mut head = k - 1;
                for j in 0..k {
                    if u[idx[j]].en == "have" && is(&t, j + 1, &[Tag::V, Tag::St, Tag::A]) {
                        u[idx[j]].en.clear();
                        if j + 2 == k {
                            mark(&mut cov, &[j]);
                            head = j;
                        }
                    }
                }
                takes_subject[head] = true;
            }
            Some(Tag::Neg) if is(&t, k + 1, &[Tag::V]) && !u[idx[k + 1]].en.contains('\'') => {
                u[idx[k]].en = "don't".into();
                mark(&mut cov, &[k, k + 1]);
                takes_subject[k] = true;
            }
            Some(Tag::Neg) if is(&t, k + 1, &[Tag::St, Tag::A]) => {
                u[idx[k]].en = "not".into();
                mark(&mut cov, &[k, k + 1]);
            }
            Some(Tag::Yet) if last => {
                u[idx[k]].en = "yet".into();
                question = true;
                mark(&mut cov, &[k - 1, k]);
            }
            Some(Tag::Yet) if is(&t, k + 1, &[Tag::V, Tag::St, Tag::A]) => {
                u[idx[k]].en = "not".into();
                let next = &mut u[idx[k + 1]].en;
                *next = if tag(&t, k + 1) == Some(Tag::V) { ing(next) } else { next.clone() } + " yet";
                mark(&mut cov, &[k, k + 1]);
            }
            _ => {}
        }
    }

    // 7. Where: "địch ở đâu" -> "where is enemy?", "đồng đội của bạn đâu" ->
    //    "where is your teammate?" (words emptied by step 2 do not count).
    let live: Vec<usize> = (0..n).filter(|&k| !u[idx[k]].en.is_empty() || is(&t, k, &[Tag::Where])).collect();
    if live.len() >= 2 && is(&t, n - 1, &[Tag::Where]) {
        question = true;
        if live.len() == 2 && is(&t, live[0], &[Tag::Pro, Tag::Who, Tag::N]) {
            let first = idx[live[0]];
            let x = u[first].en.clone();
            let be = match x.as_str() {
                "I" => "am",
                "you" | "we" | "they" => "are",
                _ => "is",
            };
            u[first].en = format!("where {be} {x}");
            u[idx[n - 1]].en.clear();
            mark(&mut cov, &[live[0], n - 1]);
        } else if live.len() == 2 && is(&t, live[0], &[Tag::V]) {
            // "đi đâu" -> "go where?"
            mark(&mut cov, &[live[0], n - 1]);
        }
    }

    // 8. A final với / cho is a plea, not a preposition: "cứu tôi với" -> "help me".
    if n >= 2 && is(&t, n - 1, &[Tag::Prep]) {
        u[idx[n - 1]].en.clear();
        mark(&mut cov, &[n - 1]);
    }

    // 9. A question word at either end makes it a question.
    if is(&t, 0, &[Tag::Q]) || is(&t, n - 1, &[Tag::Q]) {
        question = true;
    }
    if is(&t, 0, &[Tag::Q]) {
        mark(&mut cov, &[0]);
    }
    if is(&t, n - 1, &[Tag::Q]) {
        mark(&mut cov, &[n - 1]);
    }

    // 10. Verb + object noun: "đi rừng" -> "go jungle", "lấy đồ" -> "take items".
    let heads: Vec<usize> = (0..n.saturating_sub(1)).filter(|&k| is(&t, k, &[Tag::V]) && is(&t, k + 1, &[Tag::N])).collect();
    for k in heads {
        mark(&mut cov, &[k, k + 1]);
        takes_subject[k] = true;
    }
    // 11. Just a subject and a verb: "mn đi" -> "everyone go".
    if n == 2 && is(&t, 0, &[Tag::Pro, Tag::Who]) && is(&t, 1, &[Tag::V]) {
        mark(&mut cov, &[0, 1]);
    }

    // A subject in front of a rule head: "tôi không đi", "nó đang đến",
    // "bạn có đi không".
    if n >= 2 && !cov[0] && takes_subject[1] && is(&t, 0, &[Tag::Pro, Tag::Who, Tag::N]) {
        cov[0] = true;
    }
    for (k, &i) in idx.iter().enumerate() {
        covered[i] = cov[k];
    }

    if question {
        let end = &mut u[range.end - 1].trail;
        if end.is_empty() || end == "." {
            *end = "?".into();
        }
    }
}

fn object(subject: &str) -> &str {
    match subject {
        "I" => "me",
        "we" => "us",
        "they" => "them",
        other => other,
    }
}

fn possessive(owner: &str, pronoun: bool) -> String {
    match owner {
        "I" => "my".into(),
        "you" => "your".into(),
        "we" => "our".into(),
        "they" => "their".into(),
        other if pronoun => other.into(),
        other => format!("{other}'s"),
    }
}

fn contracted(pronoun: &str) -> String {
    match pronoun {
        "I" => "I'm".into(),
        "you" | "we" | "they" => format!("{pronoun}'re"),
        other => other.into(),
    }
}

/// The -ing form of a verb phrase (its first word is the verb).
pub fn ing(phrase: &str) -> String {
    let (verb, rest) = phrase.split_once(' ').unwrap_or((phrase, ""));
    if verb.ends_with("ing") || !verb.chars().all(|c| c.is_ascii_lowercase()) || verb.len() < 2 {
        return phrase.to_string();
    }
    const DOUBLE: &[&str] = &["stop", "drop", "plan", "split", "swim", "skip", "grab", "chat", "shop", "spin"];
    let b = verb.as_bytes();
    let vowel = |c: u8| b"aeiou".contains(&c);
    let cvc = b.len() == 3 && !vowel(b[0]) && vowel(b[1]) && !vowel(b[2]) && !b"wxy".contains(&b[2]);
    let form = if let Some(stem) = verb.strip_suffix("ie") {
        format!("{stem}ying")
    } else if verb.ends_with('e') && !verb.ends_with("ee") && !verb.ends_with("ye") && !verb.ends_with("oe") && verb.len() > 2 {
        format!("{}ing", &verb[..verb.len() - 1])
    } else if cvc || DOUBLE.contains(&verb) {
        format!("{verb}{}ing", verb.chars().last().unwrap_or_default())
    } else {
        format!("{verb}ing")
    };
    if rest.is_empty() { form } else { format!("{form} {rest}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ing_forms() {
        for (v, want) in [
            ("go", "going"),
            ("come here", "coming here"),
            ("run", "running"),
            ("get", "getting"),
            ("stop", "stopping"),
            ("see", "seeing"),
            ("die", "dying"),
            ("take tower", "taking tower"),
            ("buy", "buying"),
            ("fix", "fixing"),
            ("wait for me", "waiting for me"),
            ("feeding", "feeding"),
            ("split push", "splitting push"),
        ] {
            assert_eq!(ing(v), want, "{v}");
        }
    }

    fn unit(en: &str, tag: Option<Tag>) -> Unit {
        Unit { en: en.into(), tag, lead: String::new(), trail: String::new() }
    }

    #[test]
    fn untagged_words_block_every_rule() {
        let mut u = vec![unit("HP", Some(Tag::N)), unit("xyz", None), unit("low", Some(Tag::A))];
        apply(&mut u);
        assert_eq!(u.iter().map(|x| x.en.as_str()).collect::<Vec<_>>(), ["HP", "xyz", "low"]);
    }

    #[test]
    fn rules_stop_at_punctuation() {
        let mut u = vec![unit("HP", Some(Tag::N)), unit("low", Some(Tag::A))];
        u[0].trail = ",".into();
        apply(&mut u);
        assert_eq!(u[0].en, "HP");
    }

    #[test]
    fn question_mark_is_not_doubled() {
        let mut u = vec![unit("go", Some(Tag::V)), unit("no", Some(Tag::Neg))];
        u[1].trail = "?".into();
        apply(&mut u);
        assert_eq!((u[0].en.as_str(), u[1].en.as_str(), u[1].trail.as_str()), ("go", "", "?"));
    }
}
