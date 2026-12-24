use super::lock_in::{first_difference, LockInItem};
use super::words::{changed_word_indexes, contains_wording, sentence_words};
use serde::Serialize;
use std::collections::BTreeSet;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum FixHeard {
    Kept,
    CameBack,
    NotSaid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct HeardFix {
    pub mistake_id: u64,
    pub said: String,
    pub corrected: String,
    pub heard: FixHeard,
}

fn changed_span(reference: &str, text: &str) -> String {
    let words = sentence_words(text);
    let mut changed: BTreeSet<usize> = changed_word_indexes(reference, text);
    if changed.is_empty() && !words.is_empty() {
        let point = first_difference(text, reference).min(words.len());
        if point > 0 {
            changed.insert(point - 1);
        }
        if point < words.len() {
            changed.insert(point);
        }
    }
    let (Some(first), Some(last)) = (changed.first().copied(), changed.last().copied()) else {
        return String::new();
    };
    let start = first.saturating_sub(1);
    let end = (last + 2).min(words.len());
    words[start..end].join(" ")
}

pub fn heard_in(item: &LockInItem, transcript: &str) -> FixHeard {
    let kept = std::iter::once(&item.corrected)
        .chain(item.accepted.iter())
        .any(|version| contains_wording(transcript, &changed_span(&item.said, version)));
    if kept {
        FixHeard::Kept
    } else if contains_wording(transcript, &changed_span(&item.corrected, &item.said)) {
        FixHeard::CameBack
    } else {
        FixHeard::NotSaid
    }
}

pub fn heard_fix(item: &LockInItem, transcript: &str) -> HeardFix {
    HeardFix {
        mistake_id: item.mistake_id,
        said: item.said.clone(),
        corrected: item.corrected.clone(),
        heard: heard_in(item, transcript),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(said: &str, corrected: &str, accepted: &[&str]) -> LockInItem {
        LockInItem {
            mistake_id: 7,
            rule_key: None,
            question: String::new(),
            said: said.into(),
            corrected: corrected.into(),
            gaps: Vec::new(),
            accepted: accepted.iter().map(|text| (*text).to_string()).collect(),
            explanation: String::new(),
            contrast: Vec::new(),
            context: None,
            calque: None,
            reason: None,
        }
    }

    #[test]
    fn a_replaced_word_is_kept_or_came_back() {
        let item = item("I have went there", "I have gone there", &[]);
        assert_eq!(
            heard_in(&item, "Yesterday I have gone there with her."),
            FixHeard::Kept
        );
        assert_eq!(
            heard_in(&item, "Yesterday I have went there with her."),
            FixHeard::CameBack
        );
    }

    #[test]
    fn an_added_word_is_kept_and_leaving_it_out_came_back() {
        let item = item("I went to shop", "I went to the shop", &[]);
        assert_eq!(heard_in(&item, "Then I went to the shop."), FixHeard::Kept);
        assert_eq!(heard_in(&item, "Then I went to shop."), FixHeard::CameBack);
    }

    #[test]
    fn an_accepted_alternative_counts_as_kept() {
        let item = item(
            "I have went there",
            "I have gone there",
            &["I have been there"],
        );
        assert_eq!(heard_in(&item, "I have been there twice"), FixHeard::Kept);
    }

    #[test]
    fn a_correct_unrelated_use_of_the_wrong_word_is_not_said() {
        let item = item("I have went there", "I have gone there", &[]);
        assert_eq!(heard_in(&item, "I went home early"), FixHeard::NotSaid);
    }

    #[test]
    fn an_empty_transcript_says_nothing() {
        let item = item("I have went there", "I have gone there", &[]);
        assert_eq!(heard_in(&item, ""), FixHeard::NotSaid);
    }
}
