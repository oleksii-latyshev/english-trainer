use crate::phrase_drill::domain::content::DrillContent;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const FIRST_TRY: u8 = 1;
pub const SECOND_TRY: u8 = 2;
pub const RECENT_MS: i64 = 14 * 86_400_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DrillStep {
    Learn,
    Fill,
    Say,
}

impl DrillStep {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Learn => "learn",
            Self::Fill => "fill",
            Self::Say => "say",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "learn" => Some(Self::Learn),
            "fill" => Some(Self::Fill),
            "say" => Some(Self::Say),
            _ => None,
        }
    }
}

const CHECKED_STEPS: [DrillStep; 2] = [DrillStep::Fill, DrillStep::Say];
const FIRST_PASS_STEPS: [DrillStep; 3] = [DrillStep::Learn, DrillStep::Fill, DrillStep::Say];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepAttempt {
    pub phrase_key: String,
    pub step: DrillStep,
    pub try_number: u8,
    pub passed: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlannedStep {
    pub item: usize,
    pub step: DrillStep,
    pub try_number: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrillRecord {
    pub key: String,
    pub phrase: String,
    pub said: Option<String>,
    pub position: usize,
    pub status: DrillStatus,
    pub content: Option<DrillContent>,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrillStatus {
    Pending,
    Ready,
    Failed,
}

impl DrillStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Ready => "ready",
            Self::Failed => "failed",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "ready" => Self::Ready,
            "failed" => Self::Failed,
            _ => Self::Pending,
        }
    }
}

pub fn find<'a>(
    attempts: &'a [StepAttempt],
    key: &str,
    step: DrillStep,
    try_number: u8,
) -> Option<&'a StepAttempt> {
    attempts.iter().find(|attempt| {
        attempt.phrase_key == key && attempt.step == step && attempt.try_number == try_number
    })
}

pub fn snapshot_items<'a>(
    drills: &'a [DrillRecord],
    attempts: &[StepAttempt],
) -> Vec<&'a DrillRecord> {
    let started_at = attempts.iter().map(|attempt| attempt.created_at).min();
    let mut items: Vec<&DrillRecord> = drills
        .iter()
        .filter(|drill| drill.status == DrillStatus::Ready && drill.content.is_some())
        .filter(|drill| started_at.is_none_or(|started| drill.updated_at <= started))
        .collect();
    items.sort_by_key(|drill| drill.position);
    items
}

pub fn plan(keys: &[String], attempts: &[StepAttempt]) -> Vec<PlannedStep> {
    let mut steps: Vec<PlannedStep> = (0..keys.len())
        .flat_map(|item| {
            FIRST_PASS_STEPS.iter().map(move |step| PlannedStep {
                item,
                step: *step,
                try_number: FIRST_TRY,
            })
        })
        .collect();
    for (item, key) in keys.iter().enumerate() {
        for step in CHECKED_STEPS {
            if find(attempts, key, step, FIRST_TRY).is_some_and(|attempt| !attempt.passed) {
                steps.push(PlannedStep {
                    item,
                    step,
                    try_number: SECOND_TRY,
                });
            }
        }
    }
    steps
}

pub fn next_step(keys: &[String], attempts: &[StepAttempt]) -> Option<PlannedStep> {
    plan(keys, attempts).into_iter().find(|planned| {
        keys.get(planned.item)
            .is_some_and(|key| find(attempts, key, planned.step, planned.try_number).is_none())
    })
}

pub fn first_try_result(key: &str, attempts: &[StepAttempt]) -> Option<bool> {
    let fill = find(attempts, key, DrillStep::Fill, FIRST_TRY)?;
    let say = find(attempts, key, DrillStep::Say, FIRST_TRY)?;
    Some(fill.passed && say.passed)
}

pub fn comes_back(step: DrillStep, try_number: u8, passed: bool) -> bool {
    step != DrillStep::Learn && try_number == FIRST_TRY && !passed
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DrillState {
    Preparing,
    Failed,
    Ready,
    Empty,
}

pub fn state_of(drills: &[DrillRecord]) -> DrillState {
    if drills
        .iter()
        .any(|drill| drill.status == DrillStatus::Ready)
    {
        DrillState::Ready
    } else if drills
        .iter()
        .any(|drill| drill.status == DrillStatus::Pending)
    {
        DrillState::Preparing
    } else if drills.is_empty() {
        DrillState::Empty
    } else {
        DrillState::Failed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(count: usize) -> Vec<String> {
        (0..count).map(|index| format!("k{index}")).collect()
    }

    fn attempt(key: &str, step: DrillStep, try_number: u8, passed: bool) -> StepAttempt {
        StepAttempt {
            phrase_key: key.into(),
            step,
            try_number,
            passed,
            created_at: 10,
        }
    }

    fn pass_first_pass(keys: &[String], misses: &[(usize, DrillStep)]) -> Vec<StepAttempt> {
        let mut attempts = Vec::new();
        for (index, key) in keys.iter().enumerate() {
            for step in FIRST_PASS_STEPS {
                let missed = misses.contains(&(index, step));
                attempts.push(attempt(key, step, FIRST_TRY, !missed));
            }
        }
        attempts
    }

    fn order(planned: &[PlannedStep]) -> Vec<(usize, &'static str, u8)> {
        planned
            .iter()
            .map(|step| (step.item, step.step.as_str(), step.try_number))
            .collect()
    }

    #[test]
    fn the_first_pass_goes_learn_fill_say_for_each_phrase_in_order() {
        let planned = plan(&keys(2), &[]);
        assert_eq!(
            order(&planned),
            [
                (0, "learn", 1),
                (0, "fill", 1),
                (0, "say", 1),
                (1, "learn", 1),
                (1, "fill", 1),
                (1, "say", 1)
            ]
        );
    }

    #[test]
    fn misses_come_back_once_at_the_end_in_run_order() {
        let keys = keys(3);
        let attempts = pass_first_pass(&keys, &[(2, DrillStep::Fill), (0, DrillStep::Say)]);
        let planned = plan(&keys, &attempts);
        assert_eq!(planned.len(), 11);
        assert_eq!(order(&planned[9..]), [(0, "say", 2), (2, "fill", 2)]);
        assert_eq!(
            next_step(&keys, &attempts),
            Some(PlannedStep {
                item: 0,
                step: DrillStep::Say,
                try_number: SECOND_TRY
            })
        );
    }

    #[test]
    fn a_second_try_miss_does_not_come_back_again() {
        let keys = keys(1);
        let mut attempts = pass_first_pass(&keys, &[(0, DrillStep::Fill)]);
        attempts.push(attempt("k0", DrillStep::Fill, SECOND_TRY, false));
        assert_eq!(plan(&keys, &attempts).len(), 4);
        assert_eq!(next_step(&keys, &attempts), None);
    }

    #[test]
    fn a_clean_run_ends_after_the_first_pass() {
        let keys = keys(2);
        let attempts = pass_first_pass(&keys, &[]);
        assert_eq!(plan(&keys, &attempts).len(), 6);
        assert_eq!(next_step(&keys, &attempts), None);
    }

    #[test]
    fn the_run_resumes_at_the_first_step_without_an_attempt() {
        let keys = keys(2);
        let attempts = vec![
            attempt("k0", DrillStep::Learn, FIRST_TRY, true),
            attempt("k0", DrillStep::Fill, FIRST_TRY, true),
        ];
        assert_eq!(
            next_step(&keys, &attempts),
            Some(PlannedStep {
                item: 0,
                step: DrillStep::Say,
                try_number: FIRST_TRY
            })
        );
    }

    #[test]
    fn first_try_results_need_both_checked_steps() {
        let mut attempts = vec![attempt("k0", DrillStep::Fill, FIRST_TRY, true)];
        assert_eq!(first_try_result("k0", &attempts), None);
        attempts.push(attempt("k0", DrillStep::Say, FIRST_TRY, true));
        assert_eq!(first_try_result("k0", &attempts), Some(true));
        attempts[1].passed = false;
        assert_eq!(first_try_result("k0", &attempts), Some(false));
    }

    #[test]
    fn only_a_first_try_miss_of_a_checked_step_comes_back() {
        assert!(comes_back(DrillStep::Fill, FIRST_TRY, false));
        assert!(!comes_back(DrillStep::Say, SECOND_TRY, false));
        assert!(!comes_back(DrillStep::Say, FIRST_TRY, true));
        assert!(!comes_back(DrillStep::Learn, FIRST_TRY, false));
    }

    fn record(key: &str, position: usize, status: DrillStatus, updated_at: i64) -> DrillRecord {
        DrillRecord {
            key: key.into(),
            phrase: key.into(),
            said: None,
            position,
            status,
            content: (status == DrillStatus::Ready)
                .then(crate::phrase_drill::test_support::good_content),
            updated_at,
        }
    }

    #[test]
    fn the_snapshot_holds_the_ready_drills_in_debrief_order() {
        let drills = vec![
            record("b", 1, DrillStatus::Ready, 5),
            record("x", 2, DrillStatus::Failed, 5),
            record("a", 0, DrillStatus::Ready, 5),
        ];
        let keys: Vec<&str> = snapshot_items(&drills, &[])
            .iter()
            .map(|drill| drill.key.as_str())
            .collect();
        assert_eq!(keys, ["a", "b"]);
    }

    #[test]
    fn a_drill_that_became_ready_after_the_first_attempt_is_left_out() {
        let drills = vec![
            record("a", 0, DrillStatus::Ready, 5),
            record("late", 1, DrillStatus::Ready, 20),
        ];
        let attempts = vec![attempt("a", DrillStep::Learn, FIRST_TRY, true)];
        let keys: Vec<&str> = snapshot_items(&drills, &attempts)
            .iter()
            .map(|drill| drill.key.as_str())
            .collect();
        assert_eq!(keys, ["a"]);
        assert_eq!(snapshot_items(&drills, &[]).len(), 2);
    }

    #[test]
    fn the_state_follows_the_drill_statuses() {
        assert_eq!(state_of(&[]), DrillState::Empty);
        let pending = record("a", 0, DrillStatus::Pending, 1);
        let failed = record("b", 1, DrillStatus::Failed, 1);
        let ready = record("c", 2, DrillStatus::Ready, 1);
        assert_eq!(
            state_of(&[pending.clone(), failed.clone()]),
            DrillState::Preparing
        );
        assert_eq!(state_of(std::slice::from_ref(&failed)), DrillState::Failed);
        assert_eq!(state_of(&[pending, failed, ready]), DrillState::Ready);
    }
}
