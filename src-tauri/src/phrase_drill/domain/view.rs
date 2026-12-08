use super::check::SayWord;
use super::example::{split_around, ExampleView};
use super::run::{
    first_try_result, next_step, snapshot_items, state_of, DrillRecord, DrillState, DrillStep,
    PlannedStep, StepAttempt,
};
use crate::mistakes::domain::typed_diff::DiffWord;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PhraseDrillItem {
    pub key: String,
    pub phrase: String,
    pub said: Option<String>,
    pub meaning: String,
    pub when: String,
    pub not_when: String,
    pub examples: Vec<ExampleView>,
    pub gap_before: String,
    pub gap_after: String,
    pub question: String,
    pub first_try: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DrillAttemptView {
    pub item: u32,
    pub step: DrillStep,
    pub try_number: u8,
    pub passed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct NextDrillStep {
    pub item: u32,
    pub step: DrillStep,
    pub try_number: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PhraseDrillView {
    pub session_id: Option<u64>,
    pub state: DrillState,
    pub items: Vec<PhraseDrillItem>,
    pub attempts: Vec<DrillAttemptView>,
    pub next: Option<NextDrillStep>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PhraseDrillAnswered {
    pub passed: bool,
    pub diff: Vec<DiffWord>,
    pub words: Vec<SayWord>,
    pub heard: Option<String>,
    pub expected: Option<String>,
    pub comes_back: bool,
    pub next: Option<NextDrillStep>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PhraseDrillsUpdated {
    pub session_id: u64,
    pub state: DrillState,
}

fn index(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

pub fn next_view(step: Option<PlannedStep>) -> Option<NextDrillStep> {
    step.map(|planned| NextDrillStep {
        item: index(planned.item),
        step: planned.step,
        try_number: planned.try_number,
    })
}

pub fn empty_view(session_id: Option<u64>, state: DrillState) -> PhraseDrillView {
    PhraseDrillView {
        session_id,
        state,
        items: Vec::new(),
        attempts: Vec::new(),
        next: None,
    }
}

fn spaced_gap(before: &str, after: &str) -> (String, String) {
    let lead = if before.is_empty() {
        String::new()
    } else {
        format!("{before} ")
    };
    let trail = match after.chars().next() {
        None => String::new(),
        Some(first) if ".,!?;:".contains(first) => after.to_string(),
        Some(_) => format!(" {after}"),
    };
    (lead, trail)
}

fn item_of(drill: &DrillRecord, attempts: &[StepAttempt]) -> Option<PhraseDrillItem> {
    let content = drill.content.as_ref()?;
    let (gap_before, gap_after) = spaced_gap(&content.gap.before, &content.gap.after);
    Some(PhraseDrillItem {
        key: drill.key.clone(),
        phrase: drill.phrase.clone(),
        said: drill.said.clone(),
        meaning: content.meaning.clone(),
        when: content.when.clone(),
        not_when: content.not_when.clone(),
        examples: content
            .examples
            .iter()
            .map(|example| split_around(example, &content.forms))
            .collect(),
        gap_before,
        gap_after,
        question: content.question.clone(),
        first_try: first_try_result(&drill.key, attempts),
    })
}

pub fn view_of(
    session_id: u64,
    drills: &[DrillRecord],
    attempts: &[StepAttempt],
) -> PhraseDrillView {
    let state = state_of(drills);
    if state != DrillState::Ready {
        return empty_view(Some(session_id), state);
    }
    let snapshot = snapshot_items(drills, attempts);
    let keys: Vec<String> = snapshot.iter().map(|drill| drill.key.clone()).collect();
    let attempt_views = attempts
        .iter()
        .filter_map(|attempt| {
            keys.iter()
                .position(|key| *key == attempt.phrase_key)
                .map(|position| DrillAttemptView {
                    item: index(position),
                    step: attempt.step,
                    try_number: attempt.try_number,
                    passed: attempt.passed,
                })
        })
        .collect();
    PhraseDrillView {
        session_id: Some(session_id),
        state,
        items: snapshot
            .iter()
            .filter_map(|drill| item_of(drill, attempts))
            .collect(),
        attempts: attempt_views,
        next: next_view(next_step(&keys, attempts)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phrase_drill::domain::run::{DrillStatus, FIRST_TRY};
    use crate::phrase_drill::test_support::good_content;

    fn ready(key: &str, position: usize) -> DrillRecord {
        DrillRecord {
            key: key.into(),
            phrase: key.into(),
            said: Some("I did it".into()),
            position,
            status: DrillStatus::Ready,
            content: Some(good_content()),
            updated_at: 1,
        }
    }

    #[test]
    fn a_fresh_run_lists_the_items_and_starts_at_the_first_learn_step() {
        let view = view_of(7, &[ready("stand out", 0), ready("get by", 1)], &[]);
        assert_eq!(view.session_id, Some(7));
        assert_eq!(view.state, DrillState::Ready);
        assert_eq!(view.items.len(), 2);
        assert_eq!(
            view.next,
            Some(NextDrillStep {
                item: 0,
                step: DrillStep::Learn,
                try_number: FIRST_TRY
            })
        );
        assert!(view.attempts.is_empty());
    }

    #[test]
    fn an_item_snapshot_marks_the_phrase_and_spaces_the_gap() {
        let view = view_of(1, &[ready("stand out", 0)], &[]);
        let item = &view.items[0];
        assert_eq!(item.said.as_deref(), Some("I did it"));
        assert_eq!(item.examples[0].phrase, "stood out");
        assert_eq!(item.gap_before, "Your report will ");
        assert_eq!(item.gap_after, " from the others.");
        assert!(!item.question.to_lowercase().contains("stand out"));
        assert_eq!(item.first_try, None);
    }

    #[test]
    fn a_gap_followed_by_punctuation_has_no_space_before_it() {
        assert_eq!(
            spaced_gap("Her work will", "."),
            ("Her work will ".into(), ".".into())
        );
        assert_eq!(spaced_gap("", "is key"), (String::new(), " is key".into()));
    }

    #[test]
    fn the_answer_to_the_gap_is_never_sent() {
        let view = view_of(1, &[ready("stand out", 0)], &[]);
        let sent = format!("{view:?}");
        assert!(!sent.contains("answer"));
    }

    #[test]
    fn a_finished_run_has_no_next_step_and_reports_first_tries() {
        let attempts: Vec<StepAttempt> = [DrillStep::Learn, DrillStep::Fill, DrillStep::Say]
            .into_iter()
            .map(|step| StepAttempt {
                phrase_key: "stand out".into(),
                step,
                try_number: FIRST_TRY,
                passed: true,
                created_at: 5,
            })
            .collect();
        let view = view_of(1, &[ready("stand out", 0)], &attempts);
        assert_eq!(view.next, None);
        assert_eq!(view.items[0].first_try, Some(true));
        assert_eq!(view.attempts.len(), 3);
    }

    #[test]
    fn a_session_that_is_not_ready_has_no_items() {
        let mut pending = ready("stand out", 0);
        pending.status = DrillStatus::Pending;
        pending.content = None;
        let view = view_of(1, &[pending], &[]);
        assert_eq!(view.state, DrillState::Preparing);
        assert!(view.items.is_empty());
    }
}
