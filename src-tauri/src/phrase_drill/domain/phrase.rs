use crate::conversation::domain::{DebriefWord, TurnCoaching};
use crate::learning::normalization::{word_spans, WordSpan};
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
        .map(str::trim)
        .filter(|original| !original.is_empty())
        .map(str::to_string)
        .or_else(|| {
            feedback
                .upgrades
                .iter()
                .find_map(|upgrade| replaced_span(&upgrade.original, &upgrade.improved, phrase))
        })
}

fn replaced_span(original: &str, improved: &str, phrase: &str) -> Option<String> {
    let before = word_spans(original);
    let after = word_spans(improved);
    let needle: Vec<String> = word_spans(phrase)
        .into_iter()
        .map(|span| span.text)
        .collect();
    let start = (0..=after.len().checked_sub(needle.len())?).find(|&index| {
        !needle.is_empty()
            && after[index..index + needle.len()]
                .iter()
                .zip(&needle)
                .all(|(span, word)| &span.text == word)
    })?;
    let end = start + needle.len();
    let matches = common_words(&before, &after);
    if (start..end).all(|index| matches.iter().any(|&(_, matched)| matched == index)) {
        return None;
    }
    let from = matches
        .iter()
        .rev()
        .find(|&&(_, matched)| matched < start)
        .map_or(0, |&(kept, _)| kept + 1);
    let to = matches
        .iter()
        .find(|&&(_, matched)| matched >= end)
        .map_or(before.len(), |&(kept, _)| kept);
    (from < to).then(|| original[before[from].start..before[to - 1].end].to_string())
}

fn common_words(before: &[WordSpan], after: &[WordSpan]) -> Vec<(usize, usize)> {
    let mut lengths = vec![vec![0usize; after.len() + 1]; before.len() + 1];
    for i in (0..before.len()).rev() {
        for j in (0..after.len()).rev() {
            lengths[i][j] = if before[i].text == after[j].text {
                lengths[i + 1][j + 1] + 1
            } else {
                lengths[i + 1][j].max(lengths[i][j + 1])
            };
        }
    }
    let (mut i, mut j, mut pairs) = (0, 0, Vec::new());
    while i < before.len() && j < after.len() {
        if before[i].text == after[j].text {
            pairs.push((i, j));
            i += 1;
            j += 1;
        } else if lengths[i + 1][j] >= lengths[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    pairs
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

    fn upgraded(original: &str, improved: &str) -> [TurnCoaching; 1] {
        [ready(TurnFeedback {
            upgrades: vec![Upgrade {
                original: original.into(),
                improved: improved.into(),
                explanation: "e".into(),
            }],
            ..TurnFeedback::default()
        })]
    }

    #[test]
    fn the_said_context_is_only_the_words_the_phrase_replaced_in_the_upgrade() {
        let coaching = upgraded(
            "More and more sites use optimistic updates instead of just a skeleton or loader.",
            "More and more sites are relying on optimistic updates rather than just a skeleton or loader.",
        );
        let phrases = drill_phrases(&[word(1, "relying on")], &coaching);
        assert_eq!(phrases[0].said.as_deref(), Some("use"));
    }

    #[test]
    fn a_phrase_the_learner_already_said_or_only_added_has_no_said_context() {
        let kept = upgraded(
            "we are relying on caches",
            "we are relying on caches heavily",
        );
        assert_eq!(drill_phrases(&[word(1, "relying on")], &kept)[0].said, None);
        let added = upgraded("we use caches", "we use caches, relying on them");
        assert_eq!(
            drill_phrases(&[word(1, "relying on")], &added)[0].said,
            None
        );
    }

    #[test]
    fn a_phrase_without_a_replaced_fragment_has_no_said_context() {
        let coaching = [ready(TurnFeedback::default())];
        assert_eq!(drill_phrases(&[word(1, "get by")], &coaching)[0].said, None);
        assert_eq!(drill_phrases(&[word(9, "get by")], &coaching)[0].said, None);
    }
}
