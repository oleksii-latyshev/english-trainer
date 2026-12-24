use super::interview::{InterviewPlan, InterviewPosition};
use super::rehearsal::replay_questions;
use super::role_play::{RolePlayBrief, RolePlayDebrief};
use super::{DebriefWin, DebriefWord, PracticeMode, PracticePhase, RecurringMistake, TurnCoaching};
use crate::learning::focus_rule::FocusRule;
use crate::learning::habits::Habit;
use crate::learning::mistake_practice::MistakePracticeQuestion;
use crate::providers::{AnsweredBy, AttemptComparison, InterviewProgress, TalkPhrase};
use serde::{Deserialize, Serialize};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct PracticeSession {
    pub session_id: u64,
    pub opening_question: String,
    pub turn_count: usize,
    pub target_turns: usize,
    pub retry_evidence: Vec<AttemptComparison>,
    pub topic_id: String,
    pub topic_label: String,
    pub topic_custom: Option<String>,
    pub duration_goal_seconds: Option<u32>,
    pub active_duration_ms: u64,
    pub started_at: i64,
    pub is_clock_running: bool,
    pub practice_mode: PracticeMode,
    pub practice_phase: PracticePhase,
    pub written_turn_count: usize,
    pub spoken_turn_count: usize,
    pub is_mistake_practice: bool,
    pub interview: Option<InterviewProgress>,
    pub role_play: Option<RolePlayBrief>,
    pub phrases: Vec<TalkPhrase>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum InputSource {
    Voice,
    Edited,
    #[default]
    Text,
}

impl InputSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Voice => "voice",
            Self::Edited => "edited",
            Self::Text => "text",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct PracticeDialogue {
    pub session_id: u64,
    pub opening_question: String,
    pub turns: Vec<StoredTurn>,
    pub input_sources: Vec<String>,
    pub reply_times_ms: Vec<Option<u64>>,
    pub answer_durations_ms: Vec<Option<u64>>,
    pub help_used: Vec<bool>,
    pub coaching: Vec<TurnCoaching>,
    pub debrief_words: Vec<DebriefWord>,
    pub debrief_wins: Vec<DebriefWin>,
    pub habits: Vec<Habit>,
    pub focus_rule: Option<FocusRule>,
    pub role_play: Option<RolePlayDebrief>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct FinishedPracticeSession {
    pub session_id: u64,
    pub finished: bool,
    pub turn_count: usize,
    pub target_turns: usize,
    pub duration_ms: u64,
    pub topic_label: String,
    pub duration_goal_seconds: Option<u32>,
    pub numbers: crate::learning::session_stats::SessionNumbers,
    pub recurring_mistakes: Vec<RecurringMistake>,
    pub pending_coaching: usize,
    pub is_coaching_paused: bool,
    pub practice_mode: PracticeMode,
    pub practice_phase: PracticePhase,
    pub written_turn_count: usize,
    pub spoken_turn_count: usize,
    pub is_mistake_practice: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct StoredTurn {
    pub learner: String,
    pub assistant_reply: String,
    pub assistant_question: String,
    pub answered_by: Option<AnsweredBy>,
}

impl StoredTurn {
    pub(crate) fn prompt(&self) -> &str {
        if self.assistant_question.is_empty() {
            &self.assistant_reply
        } else {
            &self.assistant_question
        }
    }
}

pub struct ActiveSession {
    pub(crate) id: u64,
    pub(crate) opening_question: String,
    pub(crate) turns: Vec<StoredTurn>,
    pub(crate) in_flight: bool,
    pub(crate) reply_cancelled: Arc<AtomicBool>,
    pub(crate) topic_id: String,
    pub(crate) topic_label: String,
    pub(crate) topic_custom: Option<String>,
    pub(crate) duration_goal_seconds: Option<u32>,
    pub(crate) active_duration_ms: u64,
    pub(crate) started_at: i64,
    pub(crate) clock_anchor: Option<Instant>,
    pub(crate) practice_mode: PracticeMode,
    pub(crate) practice_phase: PracticePhase,
    pub(crate) written_turn_count: usize,
    pub(crate) is_mistake_practice: bool,
    pub(crate) mistake_questions: Vec<MistakePracticeQuestion>,
    pub(crate) steered_targets: Vec<crate::persistence::TargetKey>,
    pub(crate) interview: Option<InterviewPlan>,
    pub(crate) steers_to_rule: bool,
    pub(crate) talk_phrases: Vec<TalkPhrase>,
    pub(crate) corrected_turn: Option<usize>,
}

impl ActiveSession {
    pub(crate) fn allows_correction(&self) -> bool {
        self.practice_mode == PracticeMode::Voice
            && self.practice_phase == PracticePhase::Speaking
            && !self.is_mistake_practice
            && self.interview.is_none()
            && self.corrected_turn != Some(self.turns.len())
    }

    pub(crate) fn interview_position(&self) -> Option<InterviewPosition> {
        self.interview
            .as_ref()
            .map(|plan| plan.position(self.turns.iter().map(|turn| turn.learner.as_str())))
    }

    pub(crate) fn interview_progress(&self) -> Option<InterviewProgress> {
        let plan = self.interview.as_ref()?;
        let position = self.interview_position()?;
        Some(InterviewProgress {
            question_number: position.question_index + 1,
            question_total: plan.total(),
            is_finished: position.is_finished,
        })
    }

    pub(crate) fn current_question(&self) -> String {
        if self.is_mistake_practice {
            return self
                .mistake_questions
                .get(self.turns.len())
                .map(|item| item.question.clone())
                .unwrap_or_else(|| {
                    "You have finished all five questions. You can finish this practice."
                        .to_string()
                });
        }
        if self.practice_mode == PracticeMode::WriteThenSpeak
            && matches!(
                self.practice_phase,
                PracticePhase::Speaking | PracticePhase::SpeakingReview
            )
        {
            return replay_questions(&self.opening_question, &self.turns, self.written_turn_count)
                .get(self.turns.len().saturating_sub(self.written_turn_count))
                .cloned()
                .unwrap_or_else(|| {
                    "The spoken replay is complete. Review your answers.".to_string()
                });
        }
        self.turns
            .iter()
            .rev()
            .map(StoredTurn::prompt)
            .find(|prompt| !prompt.is_empty())
            .unwrap_or(&self.opening_question)
            .to_string()
    }
}
