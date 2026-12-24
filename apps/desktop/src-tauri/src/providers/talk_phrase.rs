use crate::mistakes::domain::words::{contains_wording, same_words};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct TalkPhrase {
    pub phrase: String,
    #[serde(skip)]
    #[ts(skip)]
    pub forms: Vec<String>,
    pub used: bool,
}

impl TalkPhrase {
    pub fn new(phrase: String, forms: Vec<String>, used: bool) -> Self {
        Self {
            phrase,
            forms,
            used,
        }
    }

    fn is_said_in(&self, transcript: &str) -> bool {
        std::iter::once(&self.phrase)
            .chain(&self.forms)
            .any(|form| contains_wording(transcript, form))
    }
}

pub fn tick_said_phrases(phrases: &mut [TalkPhrase], transcript: &str) {
    for phrase in phrases.iter_mut().filter(|phrase| !phrase.used) {
        phrase.used = phrase.is_said_in(transcript);
    }
}

pub fn unused_phrase_named(phrases: &[TalkPhrase], named: &str) -> Option<String> {
    phrases
        .iter()
        .find(|phrase| !phrase.used && same_words(&phrase.phrase, named))
        .map(|phrase| phrase.phrase.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phrases() -> Vec<TalkPhrase> {
        vec![
            TalkPhrase::new(
                "it turned out that".into(),
                vec!["it turned out that".into(), "turns out that".into()],
                false,
            ),
            TalkPhrase::new(
                "keep track of".into(),
                vec!["keep track of".into(), "kept track of".into()],
                false,
            ),
        ]
    }

    #[test]
    fn a_phrase_ticks_when_the_transcript_holds_any_of_its_forms() {
        let mut phrases = phrases();
        tick_said_phrases(&mut phrases, "Well, I kept track of the costs, honestly.");
        assert!(!phrases[0].used);
        assert!(phrases[1].used);
    }

    #[test]
    fn a_ticked_phrase_stays_ticked_on_later_answers() {
        let mut phrases = phrases();
        tick_said_phrases(&mut phrases, "It turned out that the disk was full.");
        tick_said_phrases(&mut phrases, "Nothing else to add.");
        assert!(phrases[0].used);
    }

    #[test]
    fn a_hint_counts_only_for_an_unused_phrase_of_the_day() {
        let mut phrases = phrases();
        phrases[1].used = true;
        assert_eq!(
            unused_phrase_named(&phrases, "It turned out that"),
            Some("it turned out that".into())
        );
        assert_eq!(unused_phrase_named(&phrases, "keep track of"), None);
        assert_eq!(unused_phrase_named(&phrases, "to be honest"), None);
    }

    #[test]
    fn the_prompt_sees_the_phrase_and_whether_it_was_used_but_not_its_forms() {
        let json = serde_json::to_string(&phrases()[0]).unwrap();
        assert_eq!(json, r#"{"phrase":"it turned out that","used":false}"#);
    }
}
