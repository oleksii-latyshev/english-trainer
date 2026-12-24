pub mod gaps;
pub mod prompt;
pub mod shadow;

use serde::Serialize;
use std::collections::BTreeSet;

pub const MIN_SENTENCES: usize = 3;
pub const MAX_SENTENCES: usize = 8;
pub const MAX_WORDS_PER_SENTENCE: usize = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoredStatus {
    Preparing,
    Ready,
    Failed,
}

impl StoredStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Preparing => "preparing",
            Self::Ready => "ready",
            Self::Failed => "failed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "preparing" => Some(Self::Preparing),
            "ready" => Some(Self::Ready),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredAnswer {
    pub day: String,
    pub status: StoredStatus,
    pub question: String,
    pub sentences: Vec<String>,
    pub failure: Option<String>,
    pub shadowed: BTreeSet<u32>,
    pub caught: BTreeSet<u32>,
}

impl StoredAnswer {
    pub fn preparing(day: String, question: String) -> Self {
        Self {
            day,
            status: StoredStatus::Preparing,
            question,
            sentences: Vec::new(),
            failure: None,
            shadowed: BTreeSet::new(),
            caught: BTreeSet::new(),
        }
    }

    pub fn ready(self, sentences: Vec<String>) -> Self {
        Self {
            status: StoredStatus::Ready,
            sentences,
            failure: None,
            ..self
        }
    }

    pub fn failed(self, failure: WriteFailure) -> Self {
        Self {
            status: StoredStatus::Failed,
            failure: Some(failure.as_str().to_string()),
            ..self
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnswerPhrase {
    pub phrase: String,
    pub forms: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteFailure {
    Quota,
    SignedOut,
    Unavailable,
    Timeout,
    Other,
}

impl WriteFailure {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Quota => "quota",
            Self::SignedOut => "signed_out",
            Self::Unavailable => "unavailable",
            Self::Timeout => "timeout",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ModelAnswerStatus {
    None,
    Preparing,
    Ready,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ModelAnswerView {
    pub status: ModelAnswerStatus,
    pub question: Option<String>,
    pub sentences: Vec<String>,
    pub phrases_in_it: Vec<String>,
    pub failure: Option<String>,
    pub shadowed: u32,
    pub gaps: Vec<AnswerGap>,
    pub caught: u32,
}

impl ModelAnswerView {
    pub fn none() -> Self {
        Self {
            status: ModelAnswerStatus::None,
            question: None,
            sentences: Vec::new(),
            phrases_in_it: Vec::new(),
            failure: None,
            shadowed: 0,
            gaps: Vec::new(),
            caught: 0,
        }
    }

    pub fn of(stored: &StoredAnswer, phrases: &[AnswerPhrase]) -> Self {
        let ready = stored.status == StoredStatus::Ready;
        Self {
            status: match stored.status {
                StoredStatus::Preparing => ModelAnswerStatus::Preparing,
                StoredStatus::Ready => ModelAnswerStatus::Ready,
                StoredStatus::Failed => ModelAnswerStatus::Failed,
            },
            question: Some(stored.question.clone()),
            sentences: stored.sentences.clone(),
            phrases_in_it: if ready {
                phrases_in(&stored.sentences, phrases)
            } else {
                Vec::new()
            },
            failure: stored.failure.clone(),
            shadowed: u32::try_from(stored.shadowed.len()).unwrap_or(u32::MAX),
            gaps: if ready {
                gaps::find_gaps(&stored.sentences, phrases)
                    .into_iter()
                    .map(|spot| spot.gap)
                    .collect()
            } else {
                Vec::new()
            },
            caught: u32::try_from(stored.caught.len()).unwrap_or(u32::MAX),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct AnswerGap {
    pub sentence: u32,
    pub before: String,
    pub after: String,
    pub phrase: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct GapCheck {
    pub correct: bool,
    pub answer: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ShadowWord {
    pub text: String,
    pub heard: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ShadowTake {
    pub words: Vec<ShadowWord>,
    pub heard: u32,
    pub total: u32,
}

pub fn validate(sentences: Vec<String>) -> Option<Vec<String>> {
    let trimmed: Vec<String> = sentences
        .iter()
        .map(|sentence| sentence.trim().to_string())
        .collect();
    let in_range = (MIN_SENTENCES..=MAX_SENTENCES).contains(&trimmed.len());
    let each_fits = trimmed.iter().all(|sentence| {
        let words = sentence.split_whitespace().count();
        words > 0 && words <= MAX_WORDS_PER_SENTENCE
    });
    (in_range && each_fits).then_some(trimmed)
}

pub fn phrases_in(sentences: &[String], phrases: &[AnswerPhrase]) -> Vec<String> {
    let text = sentences.join(" ");
    phrases
        .iter()
        .filter(|entry| {
            std::iter::once(&entry.phrase)
                .chain(&entry.forms)
                .any(|wording| crate::mistakes::contains_wording(&text, wording))
        })
        .map(|entry| entry.phrase.clone())
        .collect()
}

pub fn question_seed(day: &str) -> usize {
    day.bytes().fold(0usize, |sum, byte| {
        sum.wrapping_mul(31).wrapping_add(usize::from(byte))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sentences(count: usize) -> Vec<String> {
        (0..count)
            .map(|n| format!("  Sentence number {n}. "))
            .collect()
    }

    #[test]
    fn a_batch_of_three_to_eight_short_sentences_is_accepted_and_trimmed() {
        let accepted = validate(sentences(3)).unwrap();
        assert_eq!(accepted[0], "Sentence number 0.");
        assert!(validate(sentences(8)).is_some());
    }

    #[test]
    fn too_few_or_too_many_sentences_are_rejected() {
        assert_eq!(validate(sentences(2)), None);
        assert_eq!(validate(sentences(9)), None);
    }

    #[test]
    fn an_empty_or_overlong_sentence_is_rejected() {
        let mut empty = sentences(4);
        empty[1] = "   ".into();
        assert_eq!(validate(empty), None);
        let mut long = sentences(4);
        long[2] = vec!["word"; MAX_WORDS_PER_SENTENCE + 1].join(" ");
        assert_eq!(validate(long), None);
    }

    #[test]
    fn phrases_are_found_by_their_wording_or_a_form() {
        let phrases = vec![
            AnswerPhrase {
                phrase: "keep track of".into(),
                forms: vec!["kept track of".into()],
            },
            AnswerPhrase {
                phrase: "stand out".into(),
                forms: vec!["stands out".into()],
            },
        ];
        let answer = vec!["Last week I kept track of every task.".to_string()];
        assert_eq!(phrases_in(&answer, &phrases), ["keep track of"]);
    }

    #[test]
    fn the_question_seed_is_stable_for_a_day_and_differs_between_days() {
        assert_eq!(question_seed("2026-12-11"), question_seed("2026-12-11"));
        assert_ne!(question_seed("2026-12-11"), question_seed("2026-12-12"));
    }
}
