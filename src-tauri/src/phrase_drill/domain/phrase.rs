use crate::conversation::domain::{DebriefWord, TurnCoaching};
use crate::learning::{contains_phrase, normalize_phrase};
use crate::providers::TurnFeedback;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrillPhrase {
    pub key: String,
    pub phrase: String,
    pub meaning: String,
    pub said: Option<String>,
    pub position: usize,
}

pub fn coaching_settled(coaching: &[TurnCoaching]) -> bool {
    !coaching.is_empty()
        && coaching.iter().all(|state| {
            matches!(
                state,
                TurnCoaching::Ready { .. } | TurnCoaching::Failed { .. }
            )
        })
}

pub fn drill_phrases(words: &[DebriefWord], coaching: &[TurnCoaching]) -> Vec<DrillPhrase> {
    words
        .iter()
        .enumerate()
        .map(|(position, word)| DrillPhrase {
            key: normalize_phrase(&word.phrase),
            phrase: word.phrase.trim().to_string(),
            meaning: word.meaning.clone(),
            said: word
                .sequence
                .checked_sub(1)
                .and_then(|index| coaching.get(index))
                .and_then(|state| match state {
                    TurnCoaching::Ready { feedback } => said_context(feedback, &word.phrase),
                    _ => None,
                }),
            position,
        })
        .filter(|phrase| !phrase.key.is_empty())
        .collect()
}

fn said_context(feedback: &TurnFeedback, phrase: &str) -> Option<String> {
    let overlaps = |text: &str| contains_phrase(text, phrase) || contains_phrase(phrase, text);
    feedback
        .gaps
        .iter()
        .find(|gap| overlaps(&gap.word))
        .map(|gap| gap.original.as_str())
        .or_else(|| {
            feedback
                .upgrades
                .iter()
                .find(|upgrade| contains_phrase(&upgrade.improved, phrase))
                .map(|upgrade| upgrade.original.as_str())
        })
        .map(str::trim)
        .filter(|original| !original.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::{Gap, Upgrade};

    fn word(sequence: usize, phrase: &str) -> DebriefWord {
        DebriefWord {
            sequence,
            phrase: phrase.into(),
            meaning: "meaning".into(),
            example: "example".into(),
        }
    }

    fn ready(feedback: TurnFeedback) -> TurnCoaching {
        TurnCoaching::Ready { feedback }
    }

    #[test]
    fn coaching_is_settled_only_when_every_answer_is_ready_or_failed() {
        let done = ready(TurnFeedback::default());
        assert!(coaching_settled(&[
            done.clone(),
            TurnCoaching::Failed {
                reason: crate::conversation::domain::CoachingFailure::Other
            }
        ]));
        assert!(!coaching_settled(&[done.clone(), TurnCoaching::Pending]));
        assert!(!coaching_settled(&[done, TurnCoaching::Paused]));
        assert!(!coaching_settled(&[]));
    }

    #[test]
    fn a_phrase_keeps_its_debrief_order_and_a_normalised_key() {
        let coaching = [ready(TurnFeedback::default())];
        let phrases = drill_phrases(&[word(1, "Stand Out"), word(1, "get by")], &coaching);
        let keys: Vec<(&str, usize)> = phrases
            .iter()
            .map(|phrase| (phrase.key.as_str(), phrase.position))
            .collect();
        assert_eq!(keys, [("stand out", 0), ("get by", 1)]);
    }

    #[test]
    fn the_said_context_is_the_gap_fragment_the_phrase_replaced() {
        let coaching = [ready(TurnFeedback {
            gaps: vec![Gap {
                original: "very good".into(),
                word: "outstanding".into(),
                meaning: "m".into(),
            }],
            ..TurnFeedback::default()
        })];
        let phrases = drill_phrases(&[word(1, "outstanding")], &coaching);
        assert_eq!(phrases[0].said.as_deref(), Some("very good"));
    }

    #[test]
    fn the_said_context_falls_back_to_the_upgrade_original() {
        let coaching = [ready(TurnFeedback {
            upgrades: vec![Upgrade {
                original: "do the work".into(),
                improved: "get the job done".into(),
                explanation: "e".into(),
            }],
            ..TurnFeedback::default()
        })];
        let phrases = drill_phrases(&[word(1, "get the job done")], &coaching);
        assert_eq!(phrases[0].said.as_deref(), Some("do the work"));
    }

    #[test]
    fn a_phrase_without_a_replaced_fragment_has_no_said_context() {
        let coaching = [ready(TurnFeedback::default())];
        assert_eq!(drill_phrases(&[word(1, "get by")], &coaching)[0].said, None);
        assert_eq!(drill_phrases(&[word(9, "get by")], &coaching)[0].said, None);
    }
}
