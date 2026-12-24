use super::answer::same_sentence;
use super::answer_context::{context_of, AnswerContext};
use super::ladder::{next_local_day_start, Progress, TOP_STEP};
use super::lesson::{ContrastLine, WordRange};
use super::practice::{
    gap_words_of, rule_position, CandidateLesson, InputKind, RETRY_MATCH_NOTE, RETRY_MISS_NOTE,
};
use super::rules::RuleKey;
use super::self_fix::judge_fix;
use super::spoken_match::said_close_enough;
use super::words::{changed_word_indexes, sentence_words};
use crate::learning::calque::CalqueSource;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap, HashSet};
use ts_rs::TS;

pub const MAX_ITEMS: usize = 5;
pub const ROUNDS: u8 = 4;
pub const FIX_ROUND: u8 = 0;
const MAX_GAP_RANGES: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FixReason {
    PhraseOfTheWeek,
    Repeated,
    CameBack,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockInItem {
    pub mistake_id: u64,
    pub rule_key: Option<RuleKey>,
    pub question: String,
    pub said: String,
    pub corrected: String,
    pub gaps: Vec<WordRange>,
    pub accepted: Vec<String>,
    #[serde(alias = "lesson_line")]
    pub explanation: String,
    #[serde(default)]
    pub contrast: Vec<ContrastLine>,
    #[serde(default)]
    pub context: Option<AnswerContext>,
    #[serde(default)]
    pub calque: Option<CalqueSource>,
    #[serde(default)]
    pub reason: Option<FixReason>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockInCandidate {
    pub mistake_id: u64,
    pub rule_key: Option<RuleKey>,
    pub sequence: i64,
    pub question: String,
    pub said: String,
    pub corrected: String,
    pub answer: String,
    pub review_explanation: String,
    pub lesson: Option<CandidateLesson>,
    pub contrast: Vec<ContrastLine>,
    pub calque: Option<CalqueSource>,
    pub is_target_phrase: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockInAttempt {
    pub id: u64,
    pub round: u8,
    pub mistake_id: u64,
    pub try_number: u8,
    pub answer: String,
    pub passed: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockInRecord {
    pub id: u64,
    pub session_id: u64,
    pub items: Vec<LockInItem>,
    pub attempts: Vec<LockInAttempt>,
    pub created_at: i64,
    pub finished_at: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Card {
    pub round: u8,
    pub index: usize,
    pub try_number: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LadderMove {
    pub mistake_id: u64,
    pub ladder_step: u8,
    pub next_review_at: i64,
}

fn merged_ranges(indexes: &BTreeSet<usize>) -> Vec<WordRange> {
    let mut ranges: Vec<WordRange> = Vec::new();
    for &index in indexes {
        match ranges.last_mut() {
            Some(last) if last.end == index => last.end = index + 1,
            _ => ranges.push(WordRange {
                start: index,
                end: index + 1,
            }),
        }
    }
    ranges
}

pub(super) fn first_difference(said: &str, corrected: &str) -> usize {
    let before = sentence_words(said);
    let after = sentence_words(corrected);
    before
        .iter()
        .zip(after.iter())
        .position(|(left, right)| left != right)
        .unwrap_or_else(|| before.len().min(after.len()))
}

pub fn gaps_for(said: &str, corrected: &str) -> Vec<WordRange> {
    let words = sentence_words(corrected).len();
    if words == 0 {
        return Vec::new();
    }
    let mut indexes = changed_word_indexes(said, corrected);
    if indexes.is_empty() {
        indexes.insert(first_difference(said, corrected).min(words - 1));
    }
    merged_ranges(&indexes)
        .into_iter()
        .take(MAX_GAP_RANGES)
        .collect()
}

pub(super) fn item_of(candidate: LockInCandidate) -> LockInItem {
    let lesson_explanation = candidate
        .lesson
        .as_ref()
        .map(|lesson| lesson.explanation.clone())
        .filter(|text| !text.trim().is_empty());
    let lesson_ready = lesson_explanation.is_some();
    let explanation = lesson_explanation.unwrap_or(candidate.review_explanation);
    LockInItem {
        mistake_id: candidate.mistake_id,
        rule_key: candidate.rule_key,
        question: candidate.question,
        gaps: gaps_for(&candidate.said, &candidate.corrected),
        context: context_of(&candidate.answer, &candidate.said),
        contrast: if lesson_ready {
            candidate.contrast
        } else {
            Vec::new()
        },
        calque: candidate.calque.filter(|_| lesson_ready),
        reason: None,
        said: candidate.said,
        corrected: candidate.corrected,
        accepted: candidate
            .lesson
            .map(|lesson| lesson.accepted)
            .unwrap_or_default(),
        explanation: explanation.split_whitespace().collect::<Vec<_>>().join(" "),
    }
}

pub fn item_at(candidates: Vec<LockInCandidate>, sequence: i64) -> Option<LockInItem> {
    candidates
        .into_iter()
        .find(|candidate| {
            !candidate.is_target_phrase
                && candidate.sequence == sequence
                && !candidate.said.trim().is_empty()
                && !candidate.corrected.trim().is_empty()
        })
        .map(item_of)
}

pub fn select_items(mut candidates: Vec<LockInCandidate>, relapsed: &[RuleKey]) -> Vec<LockInItem> {
    candidates.retain(|candidate| {
        !candidate.said.trim().is_empty() && !candidate.corrected.trim().is_empty()
    });
    candidates.sort_by_key(|candidate| (candidate.sequence, candidate.mistake_id));
    let mut seen = HashSet::new();
    candidates.retain(|candidate| seen.insert(candidate.mistake_id));
    let mut counts: HashMap<RuleKey, usize> = HashMap::new();
    for rule in candidates.iter().filter_map(|candidate| candidate.rule_key) {
        *counts.entry(rule).or_default() += 1;
    }
    let repeated = |rule: Option<RuleKey>| {
        rule.is_some_and(|rule| {
            rule.counts_as_back_again() && counts.get(&rule).copied().unwrap_or(0) > 1
        })
    };
    let came_back = |rule: Option<RuleKey>| rule.is_some_and(|rule| relapsed.contains(&rule));
    candidates.sort_by_key(|candidate| {
        (
            Reverse(candidate.is_target_phrase),
            Reverse(repeated(candidate.rule_key)),
            Reverse(came_back(candidate.rule_key)),
            rule_position(candidate.rule_key),
            candidate.sequence,
            candidate.mistake_id,
        )
    });
    candidates.truncate(MAX_ITEMS);
    candidates
        .into_iter()
        .map(|candidate| {
            let reason = if candidate.is_target_phrase {
                Some(FixReason::PhraseOfTheWeek)
            } else if repeated(candidate.rule_key) {
                Some(FixReason::Repeated)
            } else if came_back(candidate.rule_key) {
                Some(FixReason::CameBack)
            } else {
                None
            };
            LockInItem {
                reason,
                ..item_of(candidate)
            }
        })
        .collect()
}

fn find(
    attempts: &[LockInAttempt],
    round: u8,
    mistake_id: u64,
    try_number: u8,
) -> Option<&LockInAttempt> {
    attempts.iter().find(|attempt| {
        attempt.round == round
            && attempt.mistake_id == mistake_id
            && attempt.try_number == try_number
    })
}

pub fn has_fix_round(attempts: &[LockInAttempt]) -> bool {
    attempts.is_empty() || attempts.iter().any(|attempt| attempt.round == FIX_ROUND)
}

pub fn next_card(items: &[LockInItem], attempts: &[LockInAttempt]) -> Option<Card> {
    let first_round = if has_fix_round(attempts) {
        FIX_ROUND
    } else {
        1
    };
    for round in first_round..=ROUNDS {
        let first = items
            .iter()
            .enumerate()
            .find(|(_, item)| find(attempts, round, item.mistake_id, 1).is_none());
        if let Some((index, _)) = first {
            return Some(Card {
                round,
                index,
                try_number: 1,
            });
        }
        if round == FIX_ROUND {
            continue;
        }
        let again = items.iter().enumerate().find(|(_, item)| {
            find(attempts, round, item.mistake_id, 1).is_some_and(|attempt| !attempt.passed)
                && find(attempts, round, item.mistake_id, 2).is_none()
        });
        if let Some((index, _)) = again {
            return Some(Card {
                round,
                index,
                try_number: 2,
            });
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoundPosition {
    pub number: u32,
    pub total: u32,
}

pub fn round_position(
    items: &[LockInItem],
    attempts: &[LockInAttempt],
    round: u8,
) -> RoundPosition {
    let in_round = attempts.iter().filter(|attempt| attempt.round == round);
    let answered = in_round.clone().count();
    let missed = in_round
        .filter(|attempt| round != FIX_ROUND && attempt.try_number == 1 && !attempt.passed)
        .count();
    RoundPosition {
        number: u32::try_from(answered + 1).unwrap_or(u32::MAX),
        total: u32::try_from(items.len() + missed).unwrap_or(u32::MAX),
    }
}

pub fn is_right(item: &LockInItem, round: u8, answer: &str) -> bool {
    match round {
        1 => same_sentence(&item.corrected, answer),
        2 => {
            same_sentence(&item.corrected, answer)
                || same_sentence(&gap_words_of(&item.corrected, &item.gaps).join(" "), answer)
                || item.accepted.iter().any(|kept| {
                    let gaps = gaps_for(&item.said, kept);
                    same_sentence(kept, answer)
                        || same_sentence(&gap_words_of(kept, &gaps).join(" "), answer)
                })
        }
        3 => {
            same_sentence(&item.corrected, answer)
                || item.accepted.iter().any(|kept| same_sentence(kept, answer))
        }
        _ => said_close_enough(&item.corrected, &item.gaps, answer),
    }
}

pub fn attempt_passes(
    item: &LockInItem,
    round: u8,
    answer: &str,
    input: Option<InputKind>,
) -> bool {
    match (round, input) {
        (FIX_ROUND, Some(input)) => judge_fix(item, answer, input).passes(),
        (FIX_ROUND, None) => false,
        _ => is_right(item, round, answer),
    }
}

pub fn retry_note(passed: bool) -> &'static str {
    if passed {
        RETRY_MATCH_NOTE
    } else {
        RETRY_MISS_NOTE
    }
}

pub fn first_try_passes(item: &LockInItem, attempts: &[LockInAttempt]) -> [bool; 4] {
    let mut passes = [false; 4];
    for round in 1..=ROUNDS {
        passes[usize::from(round) - 1] =
            find(attempts, round, item.mistake_id, 1).is_some_and(|attempt| attempt.passed);
    }
    passes
}

pub fn self_fixed(item: &LockInItem, attempts: &[LockInAttempt]) -> bool {
    find(attempts, FIX_ROUND, item.mistake_id, 1).is_some_and(|attempt| attempt.passed)
}

pub fn ladder_step_after(current: u8, passes: [bool; 4], self_fixed: bool) -> u8 {
    let consecutive = passes[1..].iter().take_while(|passed| **passed).count();
    let earned = u8::try_from(consecutive + 1 + usize::from(self_fixed)).unwrap_or(1);
    current.max(earned).min(TOP_STEP)
}

pub fn finishing_moves(
    items: &[LockInItem],
    attempts: &[LockInAttempt],
    progress: &[(u64, Progress)],
    now_ms: i64,
    offset_ms: i64,
) -> Vec<LadderMove> {
    let next_review_at = next_local_day_start(now_ms, offset_ms);
    items
        .iter()
        .filter_map(|item| {
            let (_, current) = progress.iter().find(|(id, _)| *id == item.mistake_id)?;
            current.fixed_at.is_none().then(|| LadderMove {
                mistake_id: item.mistake_id,
                ladder_step: ladder_step_after(
                    current.ladder_step,
                    first_try_passes(item, attempts),
                    self_fixed(item, attempts),
                ),
                next_review_at,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mistakes::domain::ladder::DAY_MS;
    use crate::mistakes::domain::lesson::ContrastLine;

    fn candidate(id: u64, rule: Option<RuleKey>, sequence: i64) -> LockInCandidate {
        LockInCandidate {
            mistake_id: id,
            rule_key: rule,
            sequence,
            question: "Where were you?".into(),
            said: "I was there since May".into(),
            corrected: "I have been there since May".into(),
            answer: "Well, I was there since May, really. Ok.".into(),
            review_explanation: "Use the perfect. Then more.".into(),
            lesson: None,
            contrast: Vec::new(),
            calque: None,
            is_target_phrase: false,
        }
    }

    fn ids(items: &[LockInItem]) -> Vec<u64> {
        items.iter().map(|item| item.mistake_id).collect()
    }

    fn item(id: u64) -> LockInItem {
        select_items(vec![candidate(id, Some(RuleKey::Articles), 1)], &[]).remove(0)
    }

    fn attempt(round: u8, id: u64, try_number: u8, passed: bool) -> LockInAttempt {
        LockInAttempt {
            id: u64::from(round) * 100 + id * 10 + u64::from(try_number),
            round,
            mistake_id: id,
            try_number,
            answer: "x".into(),
            passed,
            created_at: 1,
        }
    }

    #[test]
    fn a_rule_broken_twice_comes_first_then_a_relapse_then_grammar_then_the_answer_order() {
        let candidates = vec![
            candidate(1, Some(RuleKey::WordChoice), 1),
            candidate(2, Some(RuleKey::Prepositions), 2),
            candidate(3, Some(RuleKey::Articles), 3),
            candidate(4, Some(RuleKey::PastPerfect), 4),
            candidate(5, Some(RuleKey::Prepositions), 5),
            candidate(6, None, 6),
            candidate(7, Some(RuleKey::Articles), 7),
        ];
        let items = select_items(candidates, &[RuleKey::PastPerfect]);
        assert_eq!(ids(&items), [3, 7, 2, 5, 4]);
    }

    #[test]
    fn each_item_says_why_it_was_picked_first() {
        let mut target = candidate(9, Some(RuleKey::WordChoice), 9);
        target.is_target_phrase = true;
        let candidates = vec![
            candidate(1, Some(RuleKey::Articles), 1),
            candidate(2, Some(RuleKey::Articles), 2),
            candidate(3, Some(RuleKey::PastPerfect), 3),
            candidate(4, Some(RuleKey::Prepositions), 4),
            target,
        ];
        let items = select_items(candidates, &[RuleKey::PastPerfect]);
        let reasons: Vec<_> = items.iter().map(|item| item.reason).collect();
        assert_eq!(
            reasons,
            [
                Some(FixReason::PhraseOfTheWeek),
                Some(FixReason::Repeated),
                Some(FixReason::Repeated),
                Some(FixReason::CameBack),
                None,
            ]
        );
    }

    #[test]
    fn the_target_phrase_comes_first_whatever_its_rule_or_place() {
        let mut target = candidate(9, Some(RuleKey::WordChoice), 9);
        target.is_target_phrase = true;
        let candidates = vec![
            candidate(1, Some(RuleKey::Articles), 1),
            candidate(2, Some(RuleKey::Articles), 2),
            candidate(3, Some(RuleKey::Prepositions), 3),
            candidate(4, Some(RuleKey::Prepositions), 4),
            candidate(5, Some(RuleKey::PastPerfect), 5),
            target,
        ];
        let items = select_items(candidates, &[RuleKey::PastPerfect]);
        assert_eq!(ids(&items), [9, 1, 2, 3, 4]);
    }

    #[test]
    fn a_relapse_beats_plain_grammar_and_grammar_beats_word_choice() {
        let candidates = vec![
            candidate(1, Some(RuleKey::Collocation), 1),
            candidate(2, Some(RuleKey::WordChoice), 2),
            candidate(3, Some(RuleKey::Conditionals), 3),
            candidate(4, Some(RuleKey::Articles), 4),
            candidate(5, None, 5),
        ];
        let items = select_items(candidates.clone(), &[]);
        assert_eq!(ids(&items), [3, 4, 2, 1, 5]);
        let items = select_items(candidates, &[RuleKey::Collocation]);
        assert_eq!(ids(&items)[0], 1);
    }

    #[test]
    fn the_selection_is_capped_and_skips_empty_sentences_and_repeats() {
        let mut candidates: Vec<LockInCandidate> = (1..=8)
            .map(|id| candidate(id, Some(RuleKey::Articles), i64::try_from(id).unwrap()))
            .collect();
        candidates.push(candidate(2, Some(RuleKey::Articles), 20));
        let mut empty = candidate(9, Some(RuleKey::Articles), 0);
        empty.corrected = "  ".into();
        candidates.push(empty);
        let items = select_items(candidates, &[]);
        assert_eq!(ids(&items), [1, 2, 3, 4, 5]);
    }

    #[test]
    fn the_whole_explanation_contrast_and_accepted_variants_come_from_a_ready_lesson() {
        let mut ready = candidate(1, Some(RuleKey::Articles), 1);
        ready.contrast = vec![ContrastLine {
            label: "Use".into(),
            sentence: "I have been there".into(),
        }];
        ready.lesson = Some(CandidateLesson {
            explanation: "Since needs the perfect.  It links\nthen and now.".into(),
            gaps: vec![],
            accepted: vec!["I've been there since May".into()],
            situations: vec![],
        });
        let mut waiting = candidate(2, None, 2);
        waiting.contrast = ready.contrast.clone();
        let items = select_items(vec![ready, waiting], &[]);
        assert_eq!(
            items[0].explanation,
            "Since needs the perfect. It links then and now."
        );
        assert_eq!(items[0].contrast.len(), 1);
        assert_eq!(items[0].accepted, ["I've been there since May"]);
        assert_eq!(items[1].explanation, "Use the perfect. Then more.");
        assert!(items[1].contrast.is_empty());
        assert!(items[1].accepted.is_empty());
    }

    #[test]
    fn an_item_keeps_the_sentence_around_what_the_learner_said() {
        let context = item(1).context.unwrap();
        assert_eq!(context.before, "Well,");
        assert_eq!(context.after, ", really.");
    }

    #[test]
    fn items_stored_before_explanations_were_kept_still_load() {
        let stored = r#"{"mistake_id":1,"rule_key":null,"question":"q","said":"a","corrected":"b","gaps":[],"accepted":[],"lesson_line":"Old line."}"#;
        let item: LockInItem = serde_json::from_str(stored).unwrap();
        assert_eq!(item.explanation, "Old line.");
        assert!(item.contrast.is_empty() && item.context.is_none());
    }

    #[test]
    fn gaps_are_the_changed_words() {
        assert_eq!(
            gaps_for("I was there since May", "I have been there since May"),
            [WordRange { start: 1, end: 3 }]
        );
        assert_eq!(
            gaps_for("he go to work", "he goes to the work"),
            [
                WordRange { start: 1, end: 2 },
                WordRange { start: 3, end: 4 }
            ]
        );
    }

    #[test]
    fn a_pure_deletion_hides_the_word_where_the_sentences_first_differ() {
        assert_eq!(
            gaps_for("it looks like nice", "it looks nice"),
            [WordRange { start: 2, end: 3 }]
        );
        assert_eq!(
            gaps_for("it looks nice nice", "it looks nice"),
            [WordRange { start: 2, end: 3 }]
        );
    }

    #[test]
    fn cards_go_round_by_round_with_a_second_try_at_the_end_of_the_round() {
        let items = vec![item(1), item(2), item(3)];
        let mut attempts: Vec<LockInAttempt> = (1..=3).map(|id| attempt(0, id, 1, true)).collect();
        let mut seen = Vec::new();
        let script = [(1, 1, true), (1, 2, false), (1, 3, true), (1, 2, true)];
        for (round, id, passed) in script {
            let card = next_card(&items, &attempts).unwrap();
            seen.push((card.round, items[card.index].mistake_id, card.try_number));
            assert_eq!(card.round, round);
            assert_eq!(items[card.index].mistake_id, id);
            attempts.push(attempt(card.round, id, card.try_number, passed));
        }
        assert_eq!(seen[3], (1, 2, 2));
        let card = next_card(&items, &attempts).unwrap();
        assert_eq!(
            (card.round, items[card.index].mistake_id, card.try_number),
            (2, 1, 1)
        );
    }

    #[test]
    fn a_missed_second_try_does_not_come_back_again_and_after_round_four_there_is_no_card() {
        let items = vec![item(1), item(2)];
        let mut attempts = Vec::new();
        for round in 1..=ROUNDS {
            attempts.push(attempt(round, 1, 1, false));
            attempts.push(attempt(round, 2, 1, true));
            let card = next_card(&items, &attempts).unwrap();
            assert_eq!((card.round, card.index, card.try_number), (round, 0, 2));
            attempts.push(attempt(round, 1, 2, false));
        }
        assert_eq!(next_card(&items, &attempts), None);
    }

    #[test]
    fn the_position_counts_the_retries_of_the_round() {
        let items = vec![item(1), item(2)];
        let attempts = vec![attempt(1, 1, 1, false), attempt(1, 2, 1, true)];
        assert_eq!(
            round_position(&items, &attempts, 1),
            RoundPosition {
                number: 3,
                total: 3
            }
        );
        assert_eq!(
            round_position(&items, &attempts, 2),
            RoundPosition {
                number: 1,
                total: 2
            }
        );
    }

    #[test]
    fn each_round_checks_its_own_way() {
        let mut item = item(1);
        item.gaps = vec![WordRange { start: 1, end: 3 }];
        item.accepted = vec![
            "I have been there since May".into(),
            "I've been there since May".into(),
        ];
        assert!(is_right(&item, 1, "i have been there since may"));
        assert!(!is_right(&item, 1, "I was there since May"));
        assert!(is_right(&item, 2, "have been"));
        assert!(is_right(&item, 2, "I have been there since May."));
        assert!(!is_right(&item, 2, "was"));
        assert!(is_right(&item, 3, "I've been there since May"));
        assert!(!is_right(&item, 3, "I been there since May"));
        assert!(is_right(
            &item,
            4,
            "well I have been there since May really"
        ));
        assert!(!is_right(&item, 4, "I was there since May"));
    }

    #[test]
    fn the_gap_round_accepts_the_changed_words_of_any_accepted_sentence() {
        let mut item = item(1);
        item.said = "I am a little bit tired".into();
        item.corrected = "I am slightly tired".into();
        item.gaps = gaps_for(&item.said, &item.corrected);
        item.accepted = vec!["I am somewhat tired".into(), "I am rather tired".into()];
        assert!(is_right(&item, 2, "slightly"));
        assert!(is_right(&item, 2, "somewhat"));
        assert!(is_right(&item, 2, "Rather."));
        assert!(is_right(&item, 2, "I am somewhat tired"));
        assert!(!is_right(&item, 2, "a little bit"));
        assert!(!is_right(&item, 2, "very"));
        assert!(is_right(&item, 3, "I am rather tired"));
    }

    #[test]
    fn rounds_two_to_four_move_the_ladder_by_their_first_try_passes_and_never_down() {
        assert_eq!(ladder_step_after(1, [true, true, true, true], false), 4);
        assert_eq!(ladder_step_after(1, [true, true, true, false], false), 3);
        assert_eq!(ladder_step_after(1, [true, true, false, true], false), 2);
        assert_eq!(ladder_step_after(1, [false, false, true, true], false), 1);
        assert_eq!(ladder_step_after(1, [true, false, true, true], false), 1);
        assert_eq!(ladder_step_after(3, [true, true, false, false], false), 3);
        assert_eq!(ladder_step_after(4, [false; 4], false), 4);
    }

    #[test]
    fn a_first_try_fix_it_adds_one_step_up_to_the_top_and_a_miss_adds_nothing() {
        assert_eq!(ladder_step_after(1, [false; 4], true), 2);
        assert_eq!(ladder_step_after(1, [true, true, false, false], true), 3);
        assert_eq!(ladder_step_after(1, [true, true, true, true], true), 4);
        assert_eq!(ladder_step_after(3, [false; 4], true), 3);
        assert_eq!(ladder_step_after(1, [true, true, false, false], false), 2);
    }

    #[test]
    fn the_fix_round_comes_first_with_one_try_and_no_retry() {
        let items = vec![item(1), item(2)];
        let card = |round, index, try_number| Card {
            round,
            index,
            try_number,
        };
        assert_eq!(next_card(&items, &[]), Some(card(0, 0, 1)));
        let missed = [attempt(0, 1, 1, false)];
        assert_eq!(next_card(&items, &missed), Some(card(0, 1, 1)));
        let both = [attempt(0, 1, 1, false), attempt(0, 2, 1, true)];
        assert_eq!(next_card(&items, &both), Some(card(1, 0, 1)));
        assert_eq!(
            round_position(&items, &missed, 0),
            RoundPosition {
                number: 2,
                total: 2
            }
        );
    }

    #[test]
    fn a_lock_in_already_in_progress_without_the_fix_round_never_goes_back_to_it() {
        let items = vec![item(1), item(2)];
        let legacy = [attempt(1, 1, 1, true)];
        assert!(!has_fix_round(&legacy));
        assert_eq!(
            next_card(&items, &legacy),
            Some(Card {
                round: 1,
                index: 1,
                try_number: 1
            })
        );
        assert!(has_fix_round(&[]));
        assert!(has_fix_round(&[
            attempt(0, 1, 1, true),
            attempt(1, 1, 1, true)
        ]));
    }

    #[test]
    fn the_fix_round_is_passed_by_a_fix_and_never_by_show_me() {
        let item = item(1);
        assert!(attempt_passes(
            &item,
            0,
            "I have been there since May",
            Some(InputKind::Typed)
        ));
        assert!(!attempt_passes(&item, 0, "", None));
        assert!(!attempt_passes(
            &item,
            0,
            "I was there since May",
            Some(InputKind::Typed)
        ));
        assert!(attempt_passes(
            &item,
            1,
            "I have been there since May",
            Some(InputKind::Typed)
        ));
    }

    fn progress(step: u8, fixed_at: Option<i64>) -> Progress {
        Progress {
            ladder_step: step,
            step4_pass_days: 0,
            fixed_at,
            last_step4_pass_ms: None,
        }
    }

    #[test]
    fn finishing_moves_every_open_mistake_to_the_next_day_and_leaves_fixed_ones() {
        let items = vec![item(1), item(2), item(3)];
        let mut attempts = Vec::new();
        for round in 1..=ROUNDS {
            for id in 1..=3 {
                attempts.push(attempt(round, id, 1, id != 2 || round == 1));
            }
        }
        let now = 12 * 3_600_000;
        let moves = finishing_moves(
            &items,
            &attempts,
            &[
                (1, progress(1, None)),
                (2, progress(3, None)),
                (3, progress(1, Some(5))),
            ],
            now,
            0,
        );
        assert_eq!(
            moves,
            [
                LadderMove {
                    mistake_id: 1,
                    ladder_step: 4,
                    next_review_at: DAY_MS
                },
                LadderMove {
                    mistake_id: 2,
                    ladder_step: 3,
                    next_review_at: DAY_MS
                },
            ]
        );
    }
}
