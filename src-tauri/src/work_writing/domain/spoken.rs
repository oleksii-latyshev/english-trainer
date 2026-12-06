use crate::mistakes::{sentence_words, tokens};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct SpokenWord {
    pub text: String,
    pub said: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct SpokenPartCheck {
    pub words: Vec<SpokenWord>,
    pub all_said: bool,
}

fn expected_words(part: &str) -> Vec<(String, String)> {
    part.split_whitespace()
        .zip(sentence_words(part))
        .filter(|(_, normalised)| !normalised.is_empty())
        .map(|(shown, normalised)| {
            let text = shown
                .trim_matches(|ch: char| !ch.is_alphanumeric())
                .to_string();
            (text, normalised)
        })
        .collect()
}

fn matched(expected: &[String], heard: &[String]) -> Vec<bool> {
    let mut lengths = vec![vec![0usize; heard.len() + 1]; expected.len() + 1];
    for i in (0..expected.len()).rev() {
        for j in (0..heard.len()).rev() {
            lengths[i][j] = if expected[i] == heard[j] {
                lengths[i + 1][j + 1] + 1
            } else {
                lengths[i + 1][j].max(lengths[i][j + 1])
            };
        }
    }
    let mut said = vec![false; expected.len()];
    let (mut i, mut j) = (0, 0);
    while i < expected.len() && j < heard.len() {
        if expected[i] == heard[j] {
            said[i] = true;
            i += 1;
            j += 1;
        } else if lengths[i + 1][j] >= lengths[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    said
}

pub fn check_spoken_part(part: &str, transcript: &str) -> SpokenPartCheck {
    let shown = expected_words(part);
    let normalised: Vec<String> = shown.iter().map(|(_, word)| word.clone()).collect();
    let said = matched(&normalised, &tokens(transcript));
    let words: Vec<SpokenWord> = shown
        .into_iter()
        .zip(said)
        .map(|((text, _), said)| SpokenWord { text, said })
        .collect();
    let all_said = !words.is_empty() && words.iter().all(|word| word.said);
    SpokenPartCheck { words, all_said }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn missing(check: &SpokenPartCheck) -> Vec<&str> {
        check
            .words
            .iter()
            .filter(|word| !word.said)
            .map(|word| word.text.as_str())
            .collect()
    }

    #[test]
    fn a_full_match_ignores_case_and_punctuation() {
        let check = check_spoken_part("Hi Maria, the fix is merged.", "hi maria the fix is merged");
        assert!(check.all_said);
        assert_eq!(check.words[1].text, "Maria");
    }

    #[test]
    fn a_missing_word_is_marked() {
        let check = check_spoken_part(
            "I would rather not ship it today.",
            "I would not ship it today",
        );
        assert!(!check.all_said);
        assert_eq!(missing(&check), ["rather"]);
    }

    #[test]
    fn extra_spoken_words_are_ignored() {
        let check = check_spoken_part("Ship it today.", "well I will ship it today then");
        assert!(check.all_said);
    }

    #[test]
    fn an_empty_transcript_misses_everything() {
        let check = check_spoken_part("Ship it.", "");
        assert!(!check.all_said);
        assert_eq!(missing(&check), ["Ship", "it"]);
    }

    #[test]
    fn a_curly_apostrophe_matches_a_straight_one() {
        let check = check_spoken_part("I'll let you know.", "I\u{2019}ll let you know");
        assert!(check.all_said);
    }
}
