use super::answer_context::AnswerContext;
use super::lesson::ContrastLine;
use super::lock_in::retry_note;
use super::lock_in::{
    first_try_passes, has_fix_round, next_card, round_position, self_fixed, Card, FixReason,
    LockInItem, LockInRecord, FIX_ROUND, ROUNDS,
};
use super::practice::{
    choose_pair, sentence_view_of, GapSentenceView, InputKind, MISS_NOTE, PASS_NOTE,
};
use super::rules::RuleKey;
use super::self_fix::{feedback_of, prompt_of, FixFeedback, SelfFixPrompt};
use super::typed_diff::{typed_diff, DiffWord};
use crate::learning::calque::CalqueSource;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LockInPhase {
    NotStarted,
    InProgress,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LockInPreview {
    pub mistake_id: u64,
    pub rule_title: Option<String>,
    pub said: String,
    pub corrected: String,
    pub explanation: String,
    pub reason: Option<FixReason>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LockInSheetLine {
    pub said: String,
    pub corrected: String,
    pub explanation: String,
    pub contrast: Vec<ContrastLine>,
    pub calque: Option<CalqueSource>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LockInSheet {
    pub rule_key: RuleKey,
    pub title: String,
    pub summary: String,
    pub lines: Vec<LockInSheetLine>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LockInOffer {
    pub session_id: u64,
    pub phase: LockInPhase,
    pub has_fix_round: bool,
    pub round: Option<u8>,
    pub minutes: u32,
    pub mistakes: Vec<LockInPreview>,
    pub sheets: Vec<LockInSheet>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LockInCardView {
    pub mistake_id: u64,
    pub round: u8,
    pub is_retry: bool,
    pub question: String,
    pub said: String,
    pub context: Option<AnswerContext>,
    pub options: Vec<String>,
    pub sentence: Option<GapSentenceView>,
    pub fix: Option<SelfFixPrompt>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LockInSummaryItem {
    pub mistake_id: u64,
    pub said: String,
    pub corrected: String,
    pub first_try: Vec<bool>,
    pub self_fixed: Option<bool>,
    pub step: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LockInView {
    pub lock_in_id: u64,
    pub session_id: u64,
    pub finished: bool,
    pub has_fix_round: bool,
    pub round: u8,
    pub position: u32,
    pub round_total: u32,
    pub card: Option<LockInCardView>,
    pub summary: Option<Vec<LockInSummaryItem>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LockInResult {
    pub passed: bool,
    pub shown: bool,
    pub is_retry: bool,
    pub note: String,
    pub keep: String,
    pub typed: Option<Vec<DiffWord>>,
    pub said: Option<Vec<DiffWord>>,
    pub explanation: String,
    pub contrast: Vec<ContrastLine>,
    pub calque: Option<CalqueSource>,
    pub retry_queued: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LockInAnswered {
    pub result: LockInResult,
    pub view: LockInView,
}

const WRITE_ROUND: u8 = 3;

pub fn result_of(
    item: &LockInItem,
    card: Card,
    passed: bool,
    answer: &str,
    input: Option<InputKind>,
) -> LockInResult {
    let is_retry = card.try_number == 2;
    let shown = input.is_none();
    let feedback = if card.round == FIX_ROUND {
        feedback_of(item, answer, input, passed)
    } else {
        FixFeedback {
            note: match (is_retry, passed) {
                (true, _) => retry_note(passed),
                (false, true) => PASS_NOTE,
                (false, false) => MISS_NOTE,
            },
            keep: item.corrected.clone(),
            typed: (card.round == WRITE_ROUND && !passed)
                .then(|| typed_diff(answer, &item.corrected)),
        }
    };
    let said = (card.round == ROUNDS && input == Some(InputKind::Spoken) && !passed)
        .then(|| typed_diff(answer, &item.corrected));
    LockInResult {
        passed,
        shown,
        is_retry,
        note: feedback.note.to_string(),
        keep: feedback.keep,
        typed: feedback.typed,
        said,
        explanation: item.explanation.clone(),
        contrast: item.contrast.clone(),
        calque: item.calque.clone(),
        retry_queued: card.round != FIX_ROUND && !is_retry && !passed,
    }
}

fn rule_title(rule: Option<RuleKey>) -> Option<String> {
    rule.map(|rule| rule.info().title.to_string())
}

pub fn minutes_for(items: &[LockInItem]) -> u32 {
    u32::try_from(items.len().max(1)).unwrap_or(1)
}

fn sheets_of(items: &[LockInItem]) -> Vec<LockInSheet> {
    let mut sheets: Vec<LockInSheet> = Vec::new();
    for item in items {
        let Some(rule) = item.rule_key else {
            continue;
        };
        let line = LockInSheetLine {
            said: item.said.clone(),
            corrected: item.corrected.clone(),
            explanation: item.explanation.clone(),
            contrast: item.contrast.clone(),
            calque: item.calque.clone(),
        };
        match sheets.iter_mut().find(|sheet| sheet.rule_key == rule) {
            Some(sheet) => sheet.lines.push(line),
            None => sheets.push(LockInSheet {
                rule_key: rule,
                title: rule.info().title.to_string(),
                summary: rule.info().summary.to_string(),
                lines: vec![line],
            }),
        }
    }
    sheets
}

pub fn offer_of(
    session_id: u64,
    items: &[LockInItem],
    record: Option<&LockInRecord>,
) -> LockInOffer {
    let (phase, round) = match record {
        Some(record) if record.finished_at.is_some() => (LockInPhase::Done, None),
        Some(record) if !record.attempts.is_empty() => (
            LockInPhase::InProgress,
            next_card(&record.items, &record.attempts).map(|card| card.round),
        ),
        _ => (LockInPhase::NotStarted, None),
    };
    LockInOffer {
        session_id,
        phase,
        has_fix_round: record.is_none_or(|record| has_fix_round(&record.attempts)),
        round,
        minutes: minutes_for(items),
        mistakes: items
            .iter()
            .map(|item| LockInPreview {
                mistake_id: item.mistake_id,
                rule_title: rule_title(item.rule_key),
                said: item.said.clone(),
                corrected: item.corrected.clone(),
                explanation: item.explanation.clone(),
                reason: item.reason,
            })
            .collect(),
        sheets: sheets_of(items),
    }
}

fn card_view(item: &LockInItem, card: Card) -> LockInCardView {
    LockInCardView {
        mistake_id: item.mistake_id,
        round: card.round,
        is_retry: card.try_number == 2,
        question: item.question.clone(),
        said: item.said.clone(),
        context: item.context.clone(),
        options: if card.round == 1 {
            choose_pair(item.mistake_id, &item.said, &item.corrected)
        } else {
            Vec::new()
        },
        sentence: (card.round == 2).then(|| sentence_view_of(&item.corrected, &item.gaps)),
        fix: (card.round == FIX_ROUND).then(|| prompt_of(item)),
    }
}

pub fn view_of(record: &LockInRecord, steps: &[(u64, u8)]) -> LockInView {
    let card = next_card(&record.items, &record.attempts);
    let finished = record.finished_at.is_some() || card.is_none();
    let round = card.map_or(ROUNDS, |card| card.round);
    let position = round_position(&record.items, &record.attempts, round);
    let has_fix_round = has_fix_round(&record.attempts);
    LockInView {
        lock_in_id: record.id,
        session_id: record.session_id,
        finished,
        has_fix_round,
        round,
        position: position.number,
        round_total: position.total,
        card: card.filter(|_| !finished).and_then(|card| {
            record
                .items
                .get(card.index)
                .map(|item| card_view(item, card))
        }),
        summary: finished.then(|| {
            record
                .items
                .iter()
                .map(|item| LockInSummaryItem {
                    mistake_id: item.mistake_id,
                    said: item.said.clone(),
                    corrected: item.corrected.clone(),
                    first_try: first_try_passes(item, &record.attempts).to_vec(),
                    self_fixed: has_fix_round.then(|| self_fixed(item, &record.attempts)),
                    step: steps
                        .iter()
                        .find(|(id, _)| *id == item.mistake_id)
                        .map_or(1, |(_, step)| *step),
                })
                .collect()
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mistakes::domain::lock_in::{select_items, LockInAttempt, LockInCandidate};

    fn candidate(id: u64, rule: Option<RuleKey>) -> LockInCandidate {
        LockInCandidate {
            mistake_id: id,
            rule_key: rule,
            sequence: i64::try_from(id).unwrap(),
            question: "Where were you?".into(),
            said: "it looks like nice".into(),
            corrected: "it looks nice".into(),
            answer: "Honestly it looks like nice today. Ok.".into(),
            review_explanation: "Looks takes an adjective.".into(),
            lesson: None,
            contrast: Vec::new(),
            calque: None,
            is_target_phrase: false,
        }
    }

    fn record(attempts: Vec<LockInAttempt>, finished_at: Option<i64>) -> LockInRecord {
        LockInRecord {
            id: 4,
            session_id: 9,
            items: select_items(
                vec![
                    candidate(1, Some(RuleKey::Articles)),
                    candidate(2, Some(RuleKey::Articles)),
                    candidate(3, None),
                ],
                &[],
            ),
            attempts,
            created_at: 1,
            finished_at,
        }
    }

    fn attempt(round: u8, id: u64, passed: bool) -> LockInAttempt {
        LockInAttempt {
            id: u64::from(round) * 10 + id,
            round,
            mistake_id: id,
            try_number: 1,
            answer: "x".into(),
            passed,
            created_at: 1,
        }
    }

    #[test]
    fn the_offer_previews_every_mistake_and_groups_the_cheat_sheet_by_rule() {
        let items = record(vec![], None).items;
        let offer = offer_of(9, &items, None);
        assert_eq!(offer.phase, LockInPhase::NotStarted);
        assert!(offer.has_fix_round);
        assert_eq!(offer.minutes, 3);
        assert_eq!(offer.mistakes.len(), 3);
        assert_eq!(offer.mistakes[2].rule_title, None);
        assert_eq!(offer.sheets.len(), 1);
        assert_eq!(offer.sheets[0].lines.len(), 2);
    }

    #[test]
    fn the_offer_reports_the_round_in_progress_and_done() {
        let started = record(vec![attempt(1, 1, true)], None);
        let offer = offer_of(9, &started.items, Some(&started));
        assert_eq!(
            (offer.phase, offer.round),
            (LockInPhase::InProgress, Some(1))
        );
        assert!(!offer.has_fix_round);
        let done = record(vec![attempt(1, 1, true)], Some(5));
        let offer = offer_of(9, &done.items, Some(&done));
        assert_eq!((offer.phase, offer.round), (LockInPhase::Done, None));
    }

    #[test]
    fn a_card_carries_only_what_its_round_needs() {
        let fixes = (1..=3).map(|id| attempt(0, id, false)).collect();
        let view = view_of(&record(fixes, None), &[]);
        let card = view.card.unwrap();
        assert_eq!(card.round, 1);
        assert!(card.fix.is_none());
        assert_eq!(card.options.len(), 2);
        assert!(card.sentence.is_none());
        let second = view_of(
            &record(
                vec![
                    attempt(1, 1, true),
                    attempt(1, 2, true),
                    attempt(1, 3, true),
                ],
                None,
            ),
            &[],
        );
        assert!(!second.has_fix_round);
        let card = second.card.unwrap();
        assert_eq!(card.round, 2);
        assert!(card.options.is_empty());
        assert_eq!(
            card.sentence.unwrap().words,
            [Some("it".into()), Some("looks".into()), None]
        );
        assert_eq!((second.position, second.round_total), (1, 3));
    }

    #[test]
    fn the_first_card_asks_the_learner_to_fix_their_own_sentence() {
        let view = view_of(&record(vec![], None), &[]);
        assert!(view.has_fix_round);
        assert_eq!((view.round, view.position, view.round_total), (0, 1, 3));
        let card = view.card.unwrap();
        assert_eq!(card.round, 0);
        assert!(card.options.is_empty() && card.sentence.is_none());
        let fix = card.fix.unwrap();
        assert_eq!(fix.prefill, "it looks like nice");
        assert_eq!(fix.said_words.iter().filter(|word| word.flagged).count(), 1);
        assert_eq!(fix.hint_label, "Article");
    }

    #[test]
    fn the_summary_shows_the_fix_round_only_when_the_lock_in_had_one() {
        let mut attempts = Vec::new();
        for round in 0..=ROUNDS {
            for id in 1..=3 {
                attempts.push(attempt(round, id, round == 0 && id == 1 || round != 0));
            }
        }
        let summary = view_of(&record(attempts, None), &[]).summary.unwrap();
        assert_eq!(summary[0].self_fixed, Some(true));
        assert_eq!(summary[1].self_fixed, Some(false));
        assert_eq!(summary[0].first_try, [true; 4]);
    }

    #[test]
    fn a_card_carries_the_sentence_the_mistake_came_from() {
        let card = view_of(&record(vec![], None), &[]).card.unwrap();
        let context = card.context.unwrap();
        assert_eq!(context.before, "Honestly");
        assert_eq!(context.after, "today.");
    }

    #[test]
    fn only_a_missed_write_it_shows_the_typed_words_against_the_version_to_keep() {
        let item = record(vec![], None).items.remove(0);
        let card = |round| Card {
            round,
            index: 0,
            try_number: 1,
        };
        let typed_in = Some(InputKind::Typed);
        let missed = result_of(&item, card(3), false, "it looks like", typed_in);
        let typed = missed.typed.unwrap();
        assert_eq!(typed.len(), 4);
        assert_eq!(
            typed[2].mark,
            crate::mistakes::domain::typed_diff::DiffMark::Wrong
        );
        assert!(result_of(&item, card(3), true, "it looks nice", typed_in)
            .typed
            .is_none());
        assert!(result_of(&item, card(2), false, "x", typed_in)
            .typed
            .is_none());
        assert_eq!(missed.explanation, "Looks takes an adjective.");
    }

    #[test]
    fn only_a_missed_say_it_marks_the_spoken_words_against_the_version_to_keep() {
        let item = record(vec![], None).items.remove(0);
        let card = |round| Card {
            round,
            index: 0,
            try_number: 1,
        };
        let spoken = Some(InputKind::Spoken);
        let missed = result_of(&item, card(4), false, "it looks like", spoken);
        let said = missed.said.unwrap();
        assert_eq!(said.len(), 4);
        assert_eq!(
            said[2].mark,
            crate::mistakes::domain::typed_diff::DiffMark::Wrong
        );
        assert!(missed.typed.is_none());
        assert!(result_of(&item, card(4), true, "it looks nice", spoken)
            .said
            .is_none());
        assert!(result_of(&item, card(0), false, "it looks like", spoken)
            .said
            .is_none());
        assert!(result_of(
            &item,
            card(3),
            false,
            "it looks like",
            Some(InputKind::Typed)
        )
        .said
        .is_none());
    }

    #[test]
    fn a_missed_fix_it_diffs_what_was_typed_and_shows_no_second_try() {
        let item = record(vec![], None).items.remove(0);
        let card = Card {
            round: 0,
            index: 0,
            try_number: 1,
        };
        let typed = Some(InputKind::Typed);
        let missed = result_of(&item, card, false, "it looks like", typed);
        assert!(missed.typed.is_some() && !missed.retry_queued && !missed.shown);
        assert_eq!(missed.note, MISS_NOTE);
        let spoken = result_of(&item, card, false, "it looks like", Some(InputKind::Spoken));
        assert!(spoken.typed.is_none());
        let shown = result_of(&item, card, false, "", None);
        assert!(shown.shown && shown.typed.is_none());
        assert_eq!(shown.note, "Here is the version to keep.");
        let fixed = result_of(&item, card, true, "it looks nice", typed);
        assert_eq!(fixed.note, "You fixed it yourself.");
    }

    #[test]
    fn the_cheat_sheet_lines_explain_the_rule() {
        let items = record(vec![], None).items;
        let offer = offer_of(9, &items, None);
        assert_eq!(
            offer.sheets[0].lines[0].explanation,
            "Looks takes an adjective."
        );
    }

    #[test]
    fn a_finished_lock_in_has_a_summary_and_no_card() {
        let mut attempts = Vec::new();
        for round in 1..=ROUNDS {
            for id in 1..=3 {
                let passed = round == 1 || id == 1;
                attempts.push(attempt(round, id, passed));
                if !passed {
                    attempts.push(LockInAttempt {
                        try_number: 2,
                        ..attempt(round, id, true)
                    });
                }
            }
        }
        let view = view_of(&record(attempts, None), &[(1, 4), (2, 1)]);
        assert!(view.finished && view.card.is_none());
        let summary = view.summary.unwrap();
        assert_eq!(summary[0].first_try, [true, true, true, true]);
        assert_eq!(summary[0].step, 4);
        assert_eq!(summary[1].first_try, [true, false, false, false]);
        assert_eq!(summary[2].step, 1);
    }
}
