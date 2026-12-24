use super::content::{validate_batch, RawBatch};
use crate::phrase_drill::test_support::drill_phrase;

const SONNET_REPLY: &str = include_str!("fixtures/sonnet_reply.json");

#[test]
fn a_real_sonnet_reply_to_the_drill_prompt_passes_validation() {
    let raw: RawBatch = serde_json::from_str(SONNET_REPLY).expect("the reply parses");
    let phrases = [
        drill_phrase("roll out a fix"),
        drill_phrase("stands out"),
        drill_phrase("keep track of"),
    ];
    let validated = validate_batch(&phrases, &raw);
    assert!(validated.rejected.is_empty(), "{:?}", validated.rejected);
    assert_eq!(validated.ready.len(), 3);
    let (_, stands_out) = &validated.ready[1];
    assert_eq!(stands_out.forms[0], "stands out");
    assert!(stands_out.forms.iter().any(|form| form == "stood out"));
    let (_, roll_out) = &validated.ready[0];
    assert_eq!(roll_out.collocations.len(), 4);
    assert_eq!(
        roll_out.better.as_deref(),
        Some("We will roll out a fix for users tonight.")
    );
    assert_eq!(stands_out.better, None);
    assert!(stands_out.pattern.is_some());
    for (phrase, content) in &validated.ready {
        let build = content
            .build
            .as_ref()
            .expect("every phrase keeps its build block");
        assert!(
            !content.examples.contains(&build.sentence),
            "{}",
            phrase.key
        );
        assert!(!build.distractors.is_empty(), "{}", phrase.key);
    }
    let build = roll_out.build.as_ref().expect("build");
    assert_eq!(build.accepted.len(), 2);
    assert_eq!(build.distractors, ["make", "in"]);
}
