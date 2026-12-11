use crate::mistakes::HeardFix;
use serde::{Deserialize, Serialize};
use thiserror::Error;

const FOUR_THREE_TWO_SECONDS: [u32; 3] = [120, 90, 60];
const ONE_ROUND_SECONDS: [u32; 1] = [120];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum LessonStep {
    FixYesterday,
    Phrases,
    Talk,
    Debrief,
    LockIn,
    Retell,
    Result,
}

pub const ACTIVE_STEPS: [LessonStep; 6] = [
    LessonStep::FixYesterday,
    LessonStep::Phrases,
    LessonStep::Talk,
    LessonStep::Debrief,
    LessonStep::LockIn,
    LessonStep::Retell,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    Pending,
    Done,
    Skipped,
    NotNeeded,
}

impl StepStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Done => "done",
            Self::Skipped => "skipped",
            Self::NotNeeded => "not_needed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pending" => Some(Self::Pending),
            "done" => Some(Self::Done),
            "skipped" => Some(Self::Skipped),
            "not_needed" => Some(Self::NotNeeded),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum StepError {
    #[error("that step is not the current step of the lesson")]
    NotCurrentStep,
    #[error("the step needs the conversation or retelling it was done with")]
    MissingEvidence,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StepEvidence {
    pub session_id: Option<u64>,
    pub words_per_minute: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lesson {
    pub day: String,
    pub fix_yesterday: StepStatus,
    pub phrases: StepStatus,
    pub talk: StepStatus,
    pub debrief: StepStatus,
    pub lock_in: StepStatus,
    pub retell: StepStatus,
    pub session_id: Option<u64>,
    pub retell_session_id: Option<u64>,
    pub retell_words_per_minute: Option<u32>,
}

impl Lesson {
    pub fn new(day: String, has_fix_items: bool, has_phrases: bool) -> Self {
        Self {
            day,
            fix_yesterday: if has_fix_items {
                StepStatus::Pending
            } else {
                StepStatus::NotNeeded
            },
            phrases: if has_phrases {
                StepStatus::Pending
            } else {
                StepStatus::NotNeeded
            },
            talk: StepStatus::Pending,
            debrief: StepStatus::Pending,
            lock_in: StepStatus::Pending,
            retell: StepStatus::Pending,
            session_id: None,
            retell_session_id: None,
            retell_words_per_minute: None,
        }
    }

    pub fn status(&self, step: LessonStep) -> StepStatus {
        match step {
            LessonStep::FixYesterday => self.fix_yesterday,
            LessonStep::Phrases => self.phrases,
            LessonStep::Talk => self.talk,
            LessonStep::Debrief => self.debrief,
            LessonStep::LockIn => self.lock_in,
            LessonStep::Retell => self.retell,
            LessonStep::Result => StepStatus::Pending,
        }
    }

    fn set_status(&mut self, step: LessonStep, status: StepStatus) {
        match step {
            LessonStep::FixYesterday => self.fix_yesterday = status,
            LessonStep::Phrases => self.phrases = status,
            LessonStep::Talk => self.talk = status,
            LessonStep::Debrief => self.debrief = status,
            LessonStep::LockIn => self.lock_in = status,
            LessonStep::Retell => self.retell = status,
            LessonStep::Result => {}
        }
    }

    pub fn current(&self) -> LessonStep {
        ACTIVE_STEPS
            .into_iter()
            .find(|step| self.status(*step) == StepStatus::Pending)
            .unwrap_or(LessonStep::Result)
    }

    pub fn complete(&mut self, step: LessonStep, evidence: StepEvidence) -> Result<(), StepError> {
        if step != LessonStep::Result && self.status(step) == StepStatus::Done {
            return Ok(());
        }
        self.require_current(step)?;
        match step {
            LessonStep::Talk => {
                self.session_id = Some(evidence.session_id.ok_or(StepError::MissingEvidence)?);
            }
            LessonStep::Retell => {
                self.retell_session_id =
                    Some(evidence.session_id.ok_or(StepError::MissingEvidence)?);
                self.retell_words_per_minute = Some(
                    evidence
                        .words_per_minute
                        .ok_or(StepError::MissingEvidence)?,
                );
            }
            _ => {}
        }
        self.set_status(step, StepStatus::Done);
        Ok(())
    }

    pub fn skip(&mut self, step: LessonStep) -> Result<(), StepError> {
        if step != LessonStep::Result && self.status(step) == StepStatus::Skipped {
            return Ok(());
        }
        self.require_current(step)?;
        self.set_status(step, StepStatus::Skipped);
        if step == LessonStep::Talk {
            self.debrief = StepStatus::NotNeeded;
            self.lock_in = StepStatus::NotNeeded;
        }
        Ok(())
    }

    fn require_current(&self, step: LessonStep) -> Result<(), StepError> {
        if step == LessonStep::Result || step != self.current() {
            Err(StepError::NotCurrentStep)
        } else {
            Ok(())
        }
    }
}

pub fn retell_rounds(pace_below_target: bool) -> Vec<u32> {
    if pace_below_target {
        FOUR_THREE_TWO_SECONDS.to_vec()
    } else {
        ONE_ROUND_SECONDS.to_vec()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct StepView {
    pub step: LessonStep,
    pub status: StepStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct LessonPace {
    pub recent: u32,
    pub target: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct RetellPlan {
    pub prompt: String,
    pub from_conversation: bool,
    pub round_seconds: Vec<u32>,
    pub pace: Option<LessonPace>,
    pub is_below_target: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct SayAgainView {
    pub pace_before: Option<u32>,
    pub pace_after: u32,
    pub fixes: Vec<HeardFix>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct LessonPhrase {
    pub phrase: String,
    pub meaning: String,
    pub in_conversation: Option<String>,
    pub in_say_again: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct TomorrowFix {
    pub mistake_id: u64,
    pub said: String,
    pub corrected: String,
    pub came_back: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct DailyLessonView {
    pub day: String,
    pub current: LessonStep,
    pub steps: Vec<StepView>,
    pub session_id: Option<u64>,
    pub retell: RetellPlan,
    pub retell_words_per_minute: Option<u32>,
    pub say_again: Option<SayAgainView>,
    pub phrases: Vec<LessonPhrase>,
    pub tomorrow: Vec<TomorrowFix>,
}

impl DailyLessonView {
    pub fn new(
        lesson: &Lesson,
        retell: RetellPlan,
        say_again: Option<SayAgainView>,
        phrases: Vec<LessonPhrase>,
        tomorrow: Vec<TomorrowFix>,
    ) -> Self {
        Self {
            day: lesson.day.clone(),
            current: lesson.current(),
            steps: ACTIVE_STEPS
                .into_iter()
                .map(|step| StepView {
                    step,
                    status: lesson.status(step),
                })
                .collect(),
            session_id: lesson.session_id,
            retell,
            retell_words_per_minute: lesson.retell_words_per_minute,
            say_again,
            phrases,
            tomorrow,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lesson() -> Lesson {
        Lesson::new("2026-12-09".into(), true, false)
    }

    fn talk_evidence() -> StepEvidence {
        StepEvidence {
            session_id: Some(4),
            words_per_minute: None,
        }
    }

    fn retell_evidence() -> StepEvidence {
        StepEvidence {
            session_id: Some(9),
            words_per_minute: Some(98),
        }
    }

    #[test]
    fn a_new_lesson_starts_at_fix_yesterday_when_a_mistake_is_waiting() {
        assert_eq!(lesson().current(), LessonStep::FixYesterday);
    }

    #[test]
    fn a_new_lesson_skips_fix_yesterday_when_nothing_is_waiting() {
        let lesson = Lesson::new("2026-12-09".into(), false, false);
        assert_eq!(lesson.fix_yesterday, StepStatus::NotNeeded);
        assert_eq!(lesson.current(), LessonStep::Talk);
    }

    #[test]
    fn phrases_come_right_after_fix_yesterday_when_there_are_some() {
        let mut lesson = Lesson::new("2026-12-09".into(), true, true);
        lesson.skip(LessonStep::FixYesterday).unwrap();
        assert_eq!(lesson.current(), LessonStep::Phrases);
        lesson
            .complete(LessonStep::Phrases, StepEvidence::default())
            .unwrap();
        assert_eq!(lesson.current(), LessonStep::Talk);
    }

    #[test]
    fn a_lesson_without_phrases_skips_the_step() {
        let lesson = Lesson::new("2026-12-09".into(), false, false);
        assert_eq!(lesson.phrases, StepStatus::NotNeeded);
    }

    #[test]
    fn completing_each_step_in_order_ends_at_the_result() {
        let mut lesson = lesson();
        lesson
            .complete(LessonStep::FixYesterday, StepEvidence::default())
            .unwrap();
        lesson.complete(LessonStep::Talk, talk_evidence()).unwrap();
        lesson
            .complete(LessonStep::Debrief, StepEvidence::default())
            .unwrap();
        lesson
            .complete(LessonStep::LockIn, StepEvidence::default())
            .unwrap();
        assert_eq!(lesson.current(), LessonStep::Retell);
        lesson
            .complete(LessonStep::Retell, retell_evidence())
            .unwrap();
        assert_eq!(lesson.current(), LessonStep::Result);
        assert_eq!(lesson.session_id, Some(4));
        assert_eq!(lesson.retell_session_id, Some(9));
        assert_eq!(lesson.retell_words_per_minute, Some(98));
    }

    #[test]
    fn only_the_current_step_can_be_completed() {
        let mut lesson = lesson();
        assert_eq!(
            lesson.complete(LessonStep::Talk, talk_evidence()),
            Err(StepError::NotCurrentStep)
        );
        assert_eq!(lesson.talk, StepStatus::Pending);
    }

    #[test]
    fn completing_a_done_step_again_changes_nothing() {
        let mut lesson = lesson();
        lesson
            .complete(LessonStep::FixYesterday, StepEvidence::default())
            .unwrap();
        let before = lesson.clone();
        lesson
            .complete(LessonStep::FixYesterday, StepEvidence::default())
            .unwrap();
        assert_eq!(lesson, before);
    }

    #[test]
    fn the_result_step_has_nothing_to_complete_or_skip() {
        let mut lesson = Lesson::new("2026-12-09".into(), false, false);
        lesson.skip(LessonStep::Talk).unwrap();
        lesson.skip(LessonStep::Retell).unwrap();
        assert_eq!(lesson.current(), LessonStep::Result);
        assert_eq!(
            lesson.complete(LessonStep::Result, StepEvidence::default()),
            Err(StepError::NotCurrentStep)
        );
        assert_eq!(
            lesson.skip(LessonStep::Result),
            Err(StepError::NotCurrentStep)
        );
    }

    #[test]
    fn talk_needs_a_conversation_and_retell_needs_a_retelling_with_its_pace() {
        let mut lesson = Lesson::new("2026-12-09".into(), false, false);
        assert_eq!(
            lesson.complete(LessonStep::Talk, StepEvidence::default()),
            Err(StepError::MissingEvidence)
        );
        lesson.complete(LessonStep::Talk, talk_evidence()).unwrap();
        lesson
            .complete(LessonStep::Debrief, StepEvidence::default())
            .unwrap();
        lesson
            .complete(LessonStep::LockIn, StepEvidence::default())
            .unwrap();
        assert_eq!(
            lesson.complete(LessonStep::Retell, talk_evidence()),
            Err(StepError::MissingEvidence)
        );
        assert_eq!(lesson.retell, StepStatus::Pending);
    }

    #[test]
    fn skipping_a_step_moves_on_and_leaves_the_others_untouched() {
        let mut lesson = lesson();
        lesson.skip(LessonStep::FixYesterday).unwrap();
        assert_eq!(lesson.fix_yesterday, StepStatus::Skipped);
        assert_eq!(lesson.current(), LessonStep::Talk);
        assert_eq!(lesson.debrief, StepStatus::Pending);
    }

    #[test]
    fn skipping_the_conversation_leaves_nothing_to_debrief_or_lock_in() {
        let mut lesson = lesson();
        lesson.skip(LessonStep::FixYesterday).unwrap();
        lesson.skip(LessonStep::Talk).unwrap();
        assert_eq!(lesson.debrief, StepStatus::NotNeeded);
        assert_eq!(lesson.lock_in, StepStatus::NotNeeded);
        assert_eq!(lesson.current(), LessonStep::Retell);
    }

    #[test]
    fn only_the_current_step_can_be_skipped_and_skipping_twice_is_harmless() {
        let mut lesson = lesson();
        assert_eq!(
            lesson.skip(LessonStep::Retell),
            Err(StepError::NotCurrentStep)
        );
        lesson.skip(LessonStep::FixYesterday).unwrap();
        assert!(lesson.skip(LessonStep::FixYesterday).is_ok());
        assert_eq!(lesson.current(), LessonStep::Talk);
    }

    #[test]
    fn a_pace_below_target_asks_for_three_shorter_rounds() {
        assert_eq!(retell_rounds(true), [120, 90, 60]);
    }

    #[test]
    fn a_pace_on_target_asks_for_one_round() {
        assert_eq!(retell_rounds(false), [120]);
    }

    #[test]
    fn statuses_round_trip_through_their_stored_names() {
        for status in [
            StepStatus::Pending,
            StepStatus::Done,
            StepStatus::Skipped,
            StepStatus::NotNeeded,
        ] {
            assert_eq!(StepStatus::parse(status.as_str()), Some(status));
        }
        assert_eq!(StepStatus::parse("other"), None);
    }
}
