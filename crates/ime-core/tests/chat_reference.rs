//! The 30 reference chat sentences (tests/data/chat_vi_en.json): the instant
//! tier may mark a sentence ready to send ("●") only when its English is the
//! reference translation. Everything else must go to the AI.

use ime_core::translate::translate;

fn items() -> Vec<(String, String)> {
    let v: serde_json::Value = serde_json::from_str(include_str!("data/chat_vi_en.json")).unwrap();
    v["items"].as_array().unwrap().iter().map(|p| (p[0].as_str().unwrap().to_owned(), p[1].as_str().unwrap().to_owned())).collect()
}

/// Same words, ignoring case and final punctuation.
fn same(a: &str, b: &str) -> bool {
    let norm = |s: &str| s.trim().trim_end_matches(['.', '!', '?']).to_lowercase();
    norm(a) == norm(b)
}

#[test]
fn the_instant_tier_sends_only_reference_quality_sentences() {
    let items = items();
    assert_eq!(items.len(), 30);
    let mut ready = Vec::new();
    for (vi, reference) in &items {
        let t = translate(vi);
        assert_eq!(&t.source, vi, "typed Vietnamese reads back unchanged");
        if t.complete {
            assert!(same(&t.text, reference), "'{vi}' would be sent as '{}' (reference: '{reference}')", t.text);
            ready.push(vi.as_str());
        }
    }
    // Today only one sentence is a single lexicon phrase; the rest go to the AI.
    assert_eq!(ready, ["bạn ở đâu vậy"]);
}
