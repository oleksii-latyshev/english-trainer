use super::schedule::Review;
use crate::conversation::compare_attempts;
use crate::providers::{AttemptComparison, TurnFeedback};

pub const RUN_SIZE: usize = 5;

#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub session_id: u64,
    pub sequence: usize,
    pub question: String,
    pub said: String,
    pub feedback: TurnFeedback,
    pub review: Option<Review>,
    pub has_win: bool,
}

impl Candidate {
    pub fn review(&self, today: i64) -> Review {
        self.review.unwrap_or_else(|| Review::fresh(today))
    }

    pub fn is_due(&self, today: i64) -> bool {
        self.is_checkable() && self.review(today).is_due(today)
    }

    pub fn compare(&self, retry: &str) -> AttemptComparison {
        compare_attempts(self.sequence, &self.said, retry, &self.feedback)
    }

    pub fn findings(&self) -> usize {
        self.feedback.focus_feedback.len() + self.feedback.upgrades.len()
    }

    pub fn phrases_to_check(&self) -> Vec<String> {
        let comparison = self.compare("");
        comparison
            .words_to_take
            .into_iter()
            .chain(comparison.corrections)
            .map(|check| check.phrase)
            .collect()
    }

    pub fn is_checkable(&self) -> bool {
        !self.said.trim().is_empty()
            && !self.feedback.b2_rewrite.trim().is_empty()
            && !phrases(&self.compare("")).is_empty()
    }
}

fn phrases(comparison: &AttemptComparison) -> Vec<bool> {
    comparison
        .words_to_take
        .iter()
        .chain(&comparison.corrections)
        .map(|check| check.said)
        .collect()
}

pub fn is_pass(comparison: &AttemptComparison) -> bool {
    let said = phrases(comparison);
    !said.is_empty() && said.into_iter().all(|said| said)
}

pub fn due_count(candidates: &[Candidate], today: i64) -> usize {
    candidates
        .iter()
        .filter(|candidate| candidate.is_due(today))
        .count()
}

pub fn pick(candidates: Vec<Candidate>, today: i64) -> Vec<Candidate> {
    let mut due: Vec<Candidate> = candidates
        .into_iter()
        .filter(|candidate| candidate.is_due(today))
        .collect();
    due.sort_by_key(|candidate| {
        (
            candidate.has_win,
            candidate.review(today).due_day,
            candidate.session_id,
            candidate.sequence,
        )
    });
    due.truncate(RUN_SIZE);
    due
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::{PhraseCheck, WordToTake};

    fn feedback(phrase: &str) -> TurnFeedback {
        TurnFeedback {
            b2_rewrite: format!("I {phrase} every day."),
            words_to_take: vec![WordToTake {
                phrase: phrase.into(),
                meaning: "meaning".into(),
                example: "example".into(),
            }],
            ..TurnFeedback::default()
        }
    }

    fn candidate(session_id: u64, phrase: &str) -> Candidate {
        Candidate {
            session_id,
            sequence: 1,
            question: "What do you do?".into(),
            said: "I do it every day".into(),
            feedback: feedback(phrase),
            review: None,
            has_win: false,
        }
    }

    fn check(phrase: &str, said: bool) -> PhraseCheck {
        PhraseCheck {
            phrase: phrase.into(),
            said,
        }
    }

    #[test]
    fn a_new_answer_with_phrases_is_due_but_one_without_is_not() {
        assert!(candidate(1, "get by").is_due(10));
        let mut bare = candidate(1, "get by");
        bare.feedback.words_to_take.clear();
        assert!(!bare.is_due(10));
        let mut silent = candidate(1, "get by");
        silent.said = "  ".into();
        assert!(!silent.is_due(10));
    }

    #[test]
    fn a_scheduled_answer_waits_for_its_day_and_a_finished_one_never_returns() {
        let mut waiting = candidate(1, "get by");
        waiting.review = Some(Review::fresh(10).after(true, 10));
        assert!(!waiting.is_due(12));
        assert!(waiting.is_due(13));
        waiting.review = Some(Review::fresh(10).after(true, 10).after(true, 13));
        assert!(!waiting.is_due(100));
    }

    #[test]
    fn a_run_takes_the_longest_waiting_and_leaves_wins_last() {
        let mut candidates: Vec<Candidate> = (1..=7)
            .map(|id| candidate(id, &format!("phrase {id}")))
            .collect();
        candidates[5].has_win = true;
        candidates[6].review = Some(Review {
            due_day: 3,
            ..Review::fresh(3)
        });
        let ids: Vec<u64> = pick(candidates, 10)
            .iter()
            .map(|candidate| candidate.session_id)
            .collect();
        assert_eq!(ids, [7, 1, 2, 3, 4]);
    }

    #[test]
    fn a_win_that_is_not_due_stays_out() {
        let mut won = candidate(1, "get by");
        won.has_win = true;
        won.review = Some(Review::fresh(10).after(true, 10));
        assert!(pick(vec![won], 11).is_empty());
    }

    #[test]
    fn a_pass_needs_everything_said_and_something_to_say() {
        let mut comparison = candidate(1, "get by").compare("I get by every day");
        assert!(is_pass(&comparison));
        comparison.corrections.push(check("other", false));
        assert!(!is_pass(&comparison));
        comparison.words_to_take.clear();
        comparison.corrections.clear();
        assert!(!is_pass(&comparison));
    }

    #[test]
    fn counting_matches_picking_without_the_cap() {
        let candidates: Vec<Candidate> = (1..=7)
            .map(|id| candidate(id, &format!("phrase {id}")))
            .collect();
        assert_eq!(due_count(&candidates, 10), 7);
    }
}
