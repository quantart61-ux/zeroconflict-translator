//! Secret / sensitive-pattern detector. Matching text is never sent anywhere.

use regex::Regex;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensitiveKind {
    ApiKey,
    BearerToken,
    Jwt,
    PrivateKey,
    HexBlob,
    Base64Blob,
    PaymentCard,
}

struct Pattern {
    kind: SensitiveKind,
    re: Regex,
}

/// Left boundary for token prefixes. Not `\b`: `_` is a word char, so `\b` would
/// miss `key_sk-...` / `token_AIza...`. Any non-alphanumeric char (or start) works.
const L: &str = r"(?:^|[^A-Za-z0-9])";

static PATTERNS: LazyLock<Vec<Pattern>> = LazyLock::new(|| {
    let p = |kind, re: &str| Pattern { kind, re: Regex::new(re).expect("valid secret regex") };
    vec![
        // OpenAI / Anthropic style: sk-..., sk-proj-..., sk-ant-...
        p(SensitiveKind::ApiKey, &format!(r"{L}sk-[A-Za-z0-9_\-]{{16,}}")),
        // Stripe-style secret / restricted keys
        p(SensitiveKind::ApiKey, &format!(r"{L}(?:sk|rk)_(?:live|test)_[A-Za-z0-9]{{10,}}")),
        // Google API keys
        p(SensitiveKind::ApiKey, &format!(r"{L}AIza[0-9A-Za-z_\-]{{30,}}")),
        // GitHub tokens
        p(SensitiveKind::ApiKey, &format!(r"{L}gh[pousr]_[A-Za-z0-9]{{30,}}")),
        p(SensitiveKind::ApiKey, &format!(r"{L}github_pat_[A-Za-z0-9_]{{30,}}")),
        // AWS access key id
        p(SensitiveKind::ApiKey, &format!(r"{L}(?:AKIA|ASIA)[0-9A-Z]{{16}}(?:$|[^A-Za-z0-9])")),
        // Slack tokens
        p(SensitiveKind::ApiKey, &format!(r"{L}xox[abprs]-[A-Za-z0-9-]{{10,}}")),
        // DeepL keys (uuid + optional :fx), any letter case
        p(
            SensitiveKind::ApiKey,
            r"(?i)\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}(?::fx)?\b",
        ),
        p(SensitiveKind::BearerToken, r"(?i)\bbearer\s+[A-Za-z0-9._~+/=\-]{16,}"),
        p(SensitiveKind::Jwt, &format!(r"{L}eyJ[A-Za-z0-9_\-]{{8,}}\.[A-Za-z0-9_\-]{{8,}}\.[A-Za-z0-9_\-]{{8,}}")),
        // PEM and PGP private keys
        p(SensitiveKind::PrivateKey, r"-----BEGIN [A-Z ]*PRIVATE KEY(?: BLOCK)?-----"),
        p(SensitiveKind::HexBlob, &format!(r"{L}[0-9a-fA-F]{{32,}}(?:$|[^A-Za-z0-9])")),
        // Long unbroken base64/base64url-ish runs containing both letters and digits.
        p(SensitiveKind::Base64Blob, r"[A-Za-z0-9+/_\-]{40,}={0,2}"),
    ]
});

/// A run of digits, optionally grouped by single spaces, dashes or dots.
static CARD_CANDIDATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\d(?:[ .\-]?\d){12,}").expect("valid card regex"));

fn luhn_valid(digits: &[u8]) -> bool {
    let mut sum = 0u32;
    for (i, d) in digits.iter().rev().enumerate() {
        let mut v = u32::from(*d);
        if !i.is_multiple_of(2) {
            v *= 2;
            if v > 9 {
                v -= 9;
            }
        }
        sum += v;
    }
    sum.is_multiple_of(10)
}

fn is_card(digits: &[u8]) -> bool {
    (13..=19).contains(&digits.len()) && luhn_valid(digits) && digits.iter().any(|d| *d != digits[0])
}

fn to_digits(s: &str) -> Vec<u8> {
    s.bytes().filter(u8::is_ascii_digit).map(|b| b - b'0').collect()
}

/// A candidate span is a card if all its digits are, or if a run of consecutive
/// separator-delimited groups of >= 3 digits is (catches a card that has a stray
/// number glued in front, e.g. `1 4111 1111 1111 1111`).
fn has_card_number(text: &str) -> bool {
    CARD_CANDIDATE.find_iter(text).any(|m| {
        if is_card(&to_digits(m.as_str())) {
            return true;
        }
        let groups: Vec<&str> = m.as_str().split([' ', '-', '.']).collect();
        (0..groups.len()).any(|start| {
            let mut digits = Vec::with_capacity(19);
            for g in &groups[start..] {
                if g.len() < 3 {
                    break;
                }
                digits.extend(to_digits(g));
                if digits.len() > 19 {
                    break;
                }
                if is_card(&digits) {
                    return true;
                }
            }
            false
        })
    })
}

fn is_mixed_blob(s: &str) -> bool {
    s.chars().any(|c| c.is_ascii_digit()) && s.chars().any(|c| c.is_ascii_alphabetic())
}

/// Return the first kind of sensitive content found in `text`, if any.
/// Every match of every pattern is considered (not just the first one).
pub fn detect_sensitive(text: &str) -> Option<SensitiveKind> {
    for p in PATTERNS.iter() {
        let hit = p
            .re
            .find_iter(text)
            .any(|m| p.kind != SensitiveKind::Base64Blob || is_mixed_blob(m.as_str()));
        if hit {
            return Some(p.kind);
        }
    }
    if has_card_number(text) {
        return Some(SensitiveKind::PaymentCard);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_api_keys_and_tokens() {
        assert_eq!(detect_sensitive("my key sk-proj-AbCdEf1234567890xyzXYZ"), Some(SensitiveKind::ApiKey));
        assert_eq!(detect_sensitive("AIzaSyA1234567890abcdefghijklmnopqrstu"), Some(SensitiveKind::ApiKey));
        assert_eq!(
            detect_sensitive("Authorization: Bearer abcdefghijklmnop1234"),
            Some(SensitiveKind::BearerToken)
        );
        assert_eq!(
            detect_sensitive("eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U"),
            Some(SensitiveKind::Jwt)
        );
        assert_eq!(detect_sensitive("-----BEGIN RSA PRIVATE KEY-----"), Some(SensitiveKind::PrivateKey));
        assert_eq!(
            detect_sensitive("deadbeefdeadbeefdeadbeefdeadbeef00"),
            Some(SensitiveKind::HexBlob)
        );
        assert_eq!(
            detect_sensitive("QWxhZGRpbjpvcGVuIHNlc2FtZQ1234567890abcdefXYZ"),
            Some(SensitiveKind::Base64Blob)
        );
    }

    #[test]
    fn detects_payment_cards() {
        assert_eq!(detect_sensitive("4111 1111 1111 1111"), Some(SensitiveKind::PaymentCard));
        assert_eq!(detect_sensitive("card 5500-0000-0000-0004 ok"), Some(SensitiveKind::PaymentCard));
        // Not Luhn-valid => not a card.
        assert_eq!(detect_sensitive("1234 5678 9012 3456"), None);
    }

    #[test]
    fn review_regressions() {
        // A long letters-only word before a real (non-hex) blob must not hide the blob.
        assert_eq!(
            detect_sensitive(
                "Pneumonoultramicroscopicsilicovolcanoconiosis QWxhZGRpbjpvcGVuIHNlc2FtZQ1234567890abcdefXYZ"
            ),
            Some(SensitiveKind::Base64Blob)
        );
        // Upper-case DeepL key.
        assert_eq!(
            detect_sensitive("12345678-ABCD-EF01-2345-6789ABCDEF01:fx"),
            Some(SensitiveKind::ApiKey)
        );
        // `_` right before a token prefix.
        assert_eq!(detect_sensitive("key_sk-proj-1234567890abcdef"), Some(SensitiveKind::ApiKey));
        // Real Google keys are always `AIza` + 35 chars.
        assert_eq!(
            detect_sensitive("key_AIzaSyA1234567890abcdefghijklmnopqrstuv"),
            Some(SensitiveKind::ApiKey)
        );
        // Stripe-style keys.
        assert_eq!(detect_sensitive("sk_live_51Habcdefghij"), Some(SensitiveKind::ApiKey));
        assert_eq!(detect_sensitive("rk_test_abcdefghij12"), Some(SensitiveKind::ApiKey));
        // PGP private key block.
        assert_eq!(
            detect_sensitive("-----BEGIN PGP PRIVATE KEY BLOCK-----"),
            Some(SensitiveKind::PrivateKey)
        );
        // Dot separators and a stray number glued in front.
        assert_eq!(detect_sensitive("4111.1111.1111.1111"), Some(SensitiveKind::PaymentCard));
        assert_eq!(detect_sensitive("ref 1 4111 1111 1111 1111"), Some(SensitiveKind::PaymentCard));
        assert_eq!(detect_sensitive("order 9 5500-0000-0000-0004"), Some(SensitiveKind::PaymentCard));
        // Hex blob after an underscore.
        assert_eq!(
            detect_sensitive("token_deadbeefdeadbeefdeadbeefdeadbeef"),
            Some(SensitiveKind::HexBlob)
        );
    }

    #[test]
    fn ignores_normal_chat() {
        assert_eq!(detect_sensitive("version 1.2.3, ping 45 ms, 3 2 1 go"), None);
        assert_eq!(detect_sensitive("call 0912 345 678 tomorrow"), None);
        assert_eq!(detect_sensitive("task_queue item_list"), None);
        assert_eq!(detect_sensitive("go mid, enemy jungle at 12:30"), None);
        assert_eq!(detect_sensitive("你们在哪里？快来"), None);
        assert_eq!(detect_sensitive("ask-me later"), None);
        assert_eq!(detect_sensitive("score 15 - 12, round 24"), None);
        // A long word without digits is not a blob.
        assert_eq!(detect_sensitive("Pneumonoultramicroscopicsilicovolcanoconiosis"), None);
    }
}
