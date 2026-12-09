use super::counting::{uses_in_answers, Candidate, ConversationText};
use super::verdict::Verdict;

pub const CALM_NEEDED: u32 = 3;
pub const MAX_CALM_USES: u32 = 1;
pub const MIN_WORDS: usize = 50;
pub const RECENT: usize = 5;
const MIN_RECENT_USES: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetRecord {
    pub id: u64,
    pub phrase: String,
    pub mistake_id: Option<u64>,
    pub from_session_id: u64,
    pub since: String,
    pub done_session_id: Option<u64>,
    pub done_at: Option<i64>,
}

impl TargetRecord {
    pub fn covers(&self, session_id: u64) -> bool {
        self.from_session_id <= session_id
            && self.done_session_id.is_none_or(|done| session_id <= done)
    }
}

pub fn target_for(targets: &[TargetRecord], session_id: u64) -> Option<&TargetRecord> {
    targets
        .iter()
        .find(|target| target.done_session_id == Some(session_id))
        .or_else(|| {
            targets
                .iter()
                .filter(|target| target.covers(session_id))
                .max_by_key(|target| target.id)
        })
}

pub fn is_calm_use(uses: u32) -> bool {
    uses <= MAX_CALM_USES
}

pub fn calm_streak(counts_after_start: &[(u32, usize)], is_hit: impl Fn(u32) -> bool) -> u32 {
    let mut streak = 0;
    for &(uses, words) in counts_after_start.iter().rev() {
        if words < MIN_WORDS {
            continue;
        }
        if !is_hit(uses) {
            break;
        }
        streak += 1;
    }
    streak.min(CALM_NEEDED)
}

pub fn completed_at(
    after_start: &[(u64, u32, usize)],
    is_hit: impl Fn(u32) -> bool,
) -> Option<u64> {
    let mut streak = 0;
    for &(session_id, uses, words) in after_start {
        if words < MIN_WORDS {
            continue;
        }
        if is_hit(uses) {
            streak += 1;
            if streak >= CALM_NEEDED {
                return Some(session_id);
            }
        } else {
            streak = 0;
        }
    }
    None
}

pub fn pick_target(
    candidates: &[Candidate],
    verdicts: &[Verdict],
    already_targeted: &[String],
    recent_conversations: &[ConversationText],
) -> Option<String> {
    candidates
        .iter()
        .filter(|candidate| {
            verdicts
                .iter()
                .any(|verdict| verdict.is_crutch && verdict.phrase == candidate.phrase)
                && !already_targeted.contains(&candidate.phrase)
        })
        .map(|candidate| {
            let recent: u32 = recent_conversations
                .iter()
                .map(|conversation| uses_in_answers(&conversation.answers, &candidate.phrase))
                .sum();
            (recent, candidate)
        })
        .filter(|(recent, _)| *recent >= MIN_RECENT_USES)
        .max_by(|(left_recent, left), (right_recent, right)| {
            left_recent
                .cmp(right_recent)
                .then_with(|| left.total.cmp(&right.total))
                .then_with(|| right.phrase.cmp(&left.phrase))
        })
        .map(|(_, candidate)| candidate.phrase.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(phrase: &str, total: u32) -> Candidate {
        Candidate {
            phrase: phrase.into(),
            total,
            conversations: 3,
        }
    }

    fn verdict(phrase: &str, is_crutch: bool) -> Verdict {
        Verdict {
            phrase: phrase.into(),
            is_crutch,
            why: "why".into(),
            situation: "situation".into(),
            replacements: vec!["a".into(), "b".into()],
            calque: None,
        }
    }

    fn said(id: u64, phrase: &str, times: usize) -> ConversationText {
        ConversationText {
            session_id: id,
            answers: vec![phrase.to_string(); times],
        }
    }

    #[test]
    fn answers_under_fifty_words_are_skipped_and_loud_ones_reset_the_streak() {
        assert_eq!(calm_streak(&[], is_calm_use), 0);
        assert_eq!(calm_streak(&[(0, 60), (1, 80)], is_calm_use), 2);
        assert_eq!(calm_streak(&[(0, 60), (0, 10), (1, 80)], is_calm_use), 2);
        assert_eq!(calm_streak(&[(0, 60), (2, 80)], is_calm_use), 0);
        assert_eq!(calm_streak(&[(3, 60), (0, 80)], is_calm_use), 1);
        assert_eq!(calm_streak(&[(0, 60), (9, 49), (0, 80)], is_calm_use), 2);
    }

    #[test]
    fn the_streak_is_capped_at_three() {
        assert_eq!(calm_streak(&[(0, 60); 5], is_calm_use), CALM_NEEDED);
    }

    #[test]
    fn the_target_is_done_at_the_conversation_that_completes_three_calm_ones() {
        let counts = [
            (1, 0, 60),
            (2, 4, 70),
            (3, 1, 90),
            (4, 9, 20),
            (5, 0, 50),
            (6, 1, 55),
            (7, 0, 80),
        ];
        assert_eq!(completed_at(&counts, is_calm_use), Some(6));
        assert_eq!(completed_at(&counts[..5], is_calm_use), None);
        assert_eq!(completed_at(&counts[..4], is_calm_use), None);
    }

    #[test]
    fn short_conversations_neither_complete_nor_break_a_streak() {
        let counts = [(1, 0, 60), (2, 0, 10), (3, 5, 10), (4, 0, 60), (5, 0, 60)];
        assert_eq!(completed_at(&counts, is_calm_use), Some(5));
    }

    #[test]
    fn a_loud_conversation_restarts_the_count() {
        let counts = [(1, 0, 60), (2, 0, 60), (3, 2, 60), (4, 0, 60), (5, 0, 60)];
        assert_eq!(completed_at(&counts, is_calm_use), None);
    }

    #[test]
    fn the_most_used_crutch_of_the_last_conversations_is_picked() {
        let candidates = [
            candidate("alpha beta gamma", 20),
            candidate("delta eps zeta", 30),
        ];
        let verdicts = [
            verdict("alpha beta gamma", true),
            verdict("delta eps zeta", true),
        ];
        let recent = [said(1, "alpha beta gamma", 2), said(2, "delta eps zeta", 3)];
        assert_eq!(
            pick_target(&candidates, &verdicts, &[], &recent).as_deref(),
            Some("delta eps zeta")
        );
    }

    #[test]
    fn natural_unjudged_and_already_targeted_chunks_are_never_picked() {
        let candidates = [
            candidate("alpha beta gamma", 20),
            candidate("delta eps zeta", 30),
            candidate("eta theta iota", 10),
            candidate("kappa lambda mu", 5),
        ];
        let verdicts = [
            verdict("alpha beta gamma", false),
            verdict("delta eps zeta", true),
            verdict("eta theta iota", true),
        ];
        let recent = [
            said(1, "alpha beta gamma", 5),
            said(2, "delta eps zeta", 5),
            said(3, "eta theta iota", 2),
            said(4, "kappa lambda mu", 9),
        ];
        let before = ["delta eps zeta".to_string()];
        assert_eq!(
            pick_target(&candidates, &verdicts, &before, &recent).as_deref(),
            Some("eta theta iota")
        );
    }

    #[test]
    fn a_crutch_needs_two_uses_in_the_recent_conversations() {
        let candidates = [candidate("alpha beta gamma", 20)];
        let verdicts = [verdict("alpha beta gamma", true)];
        assert_eq!(
            pick_target(
                &candidates,
                &verdicts,
                &[],
                &[said(1, "alpha beta gamma", 1)]
            ),
            None
        );
        assert_eq!(
            pick_target(
                &candidates,
                &verdicts,
                &[],
                &[said(1, "alpha beta gamma", 2)]
            )
            .as_deref(),
            Some("alpha beta gamma")
        );
    }

    #[test]
    fn ties_go_to_the_higher_total_then_the_earlier_phrase() {
        let verdicts = [
            verdict("beta beta beta", true),
            verdict("alpha alpha alpha", true),
        ];
        let recent = [
            said(1, "beta beta beta", 2),
            said(2, "alpha alpha alpha", 2),
        ];
        let by_total = [
            candidate("beta beta beta", 30),
            candidate("alpha alpha alpha", 20),
        ];
        assert_eq!(
            pick_target(&by_total, &verdicts, &[], &recent).as_deref(),
            Some("beta beta beta")
        );
        let by_phrase = [
            candidate("beta beta beta", 20),
            candidate("alpha alpha alpha", 20),
        ];
        assert_eq!(
            pick_target(&by_phrase, &verdicts, &[], &recent).as_deref(),
            Some("alpha alpha alpha")
        );
    }

    fn record(id: u64, from: u64, done: Option<u64>) -> TargetRecord {
        TargetRecord {
            id,
            phrase: format!("phrase {id}"),
            mistake_id: None,
            from_session_id: from,
            since: "2026-12-01".into(),
            done_session_id: done,
            done_at: done.map(|_| 1),
        }
    }

    #[test]
    fn a_conversation_belongs_to_the_newest_target_that_covers_it() {
        let targets = [record(1, 3, Some(8)), record(2, 9, None)];
        assert!(target_for(&targets, 2).is_none());
        assert_eq!(target_for(&targets, 3).map(|target| target.id), Some(1));
        assert_eq!(target_for(&targets, 7).map(|target| target.id), Some(1));
        assert_eq!(target_for(&targets, 9).map(|target| target.id), Some(2));
        assert_eq!(target_for(&targets, 20).map(|target| target.id), Some(2));
    }

    #[test]
    fn the_conversation_that_finished_a_target_shows_it_even_when_the_next_was_chosen_there() {
        let targets = [record(1, 3, Some(8)), record(2, 8, None)];
        assert_eq!(target_for(&targets, 8).map(|target| target.id), Some(1));
        assert_eq!(target_for(&targets, 9).map(|target| target.id), Some(2));
    }

    #[test]
    fn the_same_streak_maths_counts_conversations_that_reach_a_minimum_of_uses() {
        let reaches_two = |uses: u32| uses >= 2;

        assert_eq!(calm_streak(&[(0, 60), (2, 80), (3, 80)], reaches_two), 2);
        assert_eq!(calm_streak(&[(2, 60), (1, 80)], reaches_two), 0);
        assert_eq!(calm_streak(&[(2, 60), (0, 10), (2, 80)], reaches_two), 2);
        let counts = [(1, 2, 60), (2, 1, 60), (3, 2, 60), (4, 2, 60), (5, 2, 60)];
        assert_eq!(completed_at(&counts, reaches_two), Some(5));
        assert_eq!(completed_at(&counts[..4], reaches_two), None);
    }
}
