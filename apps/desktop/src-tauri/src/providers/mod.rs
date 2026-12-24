pub(crate) mod agy;
mod answer_plan;
mod answered_by;
mod apple;
mod background;
pub(crate) mod claude;
mod context;
mod gemini;
mod ipc;
mod plain_prompt;
mod race;
mod reply_text;
mod rescue;
mod settings;
pub(crate) mod spoken_review;
mod talk_phrase;
pub use crate::ai_settings::{AgyModel, AiSettings, ConversationProvider, EvaStyle};
pub use answer_plan::{parse_answer_plan, AnswerPlan};
pub use answered_by::{AnswerProvider, AnsweredBy};
pub use apple::AppleHelper;
pub use background::generate_rescue;
pub use background::{
    coach_answers, generate_mistake_questions, generate_review_material, review_usage_batch,
    run_background_json,
};
pub use gemini::{find_word, generate_answer_plan, generate_structured, StructuredRequest};
pub use rescue::{RescueKind, RescueRequest, RescueResponse};
#[cfg(test)]
pub use spoken_review::GeneratedReviewMaterial;
pub use spoken_review::{
    parse_review_material_result, ReviewMaterialRequest, ReviewMaterialResult, ReviewTarget,
};
pub use talk_phrase::{tick_said_phrases, unused_phrase_named, TalkPhrase};

use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use ts_rs::TS;

const APPLE_BACKUP_AFTER: Duration = Duration::from_millis(2_000);

const AGY_MAX_TURNS: usize = 8;
const AGY_MAX_CHARS: usize = 8_000;
const AGY_MAX_QUESTIONS: usize = 10;

#[cfg(test)]
pub(crate) fn primary_prompt_chars(context: &ConversationContext) -> usize {
    plain_prompt::instructions(context).chars().count()
        + plain_prompt::dialogue(context)
            .iter()
            .map(|line| line.text.chars().count())
            .sum::<usize>()
}

pub(crate) fn resolve_claude_binary() -> Option<std::path::PathBuf> {
    claude::runner::resolve_binary()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum ReplyStreamEvent {
    Delta { text: String },
}

#[cfg(test)]
#[cfg(unix)]
pub fn generate_configured_turn(
    context: &ConversationContext,
    settings: &AiSettings,
    apple: &AppleHelper,
    on_delta: &mut dyn FnMut(&str),
) -> Result<ConversationTurn, ProviderError> {
    generate_configured_turn_cancellable(
        context,
        settings,
        apple,
        on_delta,
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
    )
}

pub fn generate_configured_turn_cancellable(
    context: &ConversationContext,
    settings: &AiSettings,
    apple: &AppleHelper,
    on_delta: &mut dyn FnMut(&str),
    cancelled: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> Result<ConversationTurn, ProviderError> {
    if cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(cancelled_reply());
    }
    let mut styled = context.clone();
    styled.eva_style = settings.eva_style;
    let context = &styled;
    measure_turn(on_delta, |forward| match settings.provider {
        ConversationProvider::Agy => {
            let context = context.compact(AGY_MAX_TURNS, AGY_MAX_CHARS, AGY_MAX_QUESTIONS);
            let mut turn =
                agy::conversation::generate_turn_with_model(&context, settings.agy_model)?;
            if cancelled.load(std::sync::atomic::Ordering::Acquire) {
                return Err(cancelled_reply());
            }
            turn.answered_by = Some(AnsweredBy::agy(settings.agy_model));
            forward(&format!(
                "{} {}",
                turn.spoken_reply,
                turn.question.as_deref().unwrap_or_default()
            ));
            Ok(turn)
        }
        ConversationProvider::Apple => {
            apple.generate_turn_cancellable(context, forward, &cancelled)
        }
        ConversationProvider::Gemini => {
            let backup = race::Backup {
                leg: apple.backup_leg_cancellable(context.clone(), cancelled.clone()),
                after: APPLE_BACKUP_AFTER,
                label: AnsweredBy::apple(true),
            };
            gemini::generate_turn_cancellable(context, Some(backup), forward, &cancelled)
        }
    })
}

pub fn prewarm_provider(settings: &AiSettings, apple: &AppleHelper) -> Result<(), ProviderError> {
    match settings.provider {
        ConversationProvider::Apple => apple.prewarm(),
        ConversationProvider::Gemini => {
            let _ = apple.prewarm();
            gemini::prewarm()
        }
        ConversationProvider::Agy => Ok(()),
    }
}

fn measure_turn(
    on_delta: &mut dyn FnMut(&str),
    generate: impl FnOnce(&mut dyn FnMut(&str)) -> Result<ConversationTurn, ProviderError>,
) -> Result<ConversationTurn, ProviderError> {
    let started_at = Instant::now();
    let mut first_token_ms = None;
    let mut gate = reply_text::HintGate::default();
    let mut forward = |text: &str| {
        if first_token_ms.is_none() {
            first_token_ms = Some(elapsed_ms(started_at));
        }
        let spoken = gate.spoken(text);
        if !spoken.is_empty() {
            on_delta(spoken);
        }
    };
    let mut turn = generate(&mut forward)?;
    turn.provider_latency_ms = Some(elapsed_ms(started_at));
    turn.first_token_ms = first_token_ms;
    Ok(turn)
}

fn elapsed_ms(started_at: Instant) -> u64 {
    u64::try_from(started_at.elapsed().as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
#[cfg(unix)]
pub trait ConversationEngine: Send + Sync {
    fn generate_turn(
        &self,
        context: &ConversationContext,
    ) -> Result<ConversationTurn, ProviderError>;
}

pub trait UsageReviewEngine: Send + Sync {
    fn review_usage(
        &self,
        request: &UsageReviewRequest,
    ) -> Result<UsageReviewResponse, ProviderError>;
}

pub trait RescueEngine: Send + Sync {
    fn generate_rescue(&self, request: &RescueRequest) -> Result<RescueResponse, ProviderError>;
}

pub trait ReviewMaterialEngine: Send + Sync {
    fn generate_review_material(
        &self,
        request: &ReviewMaterialRequest,
    ) -> Result<ReviewMaterialResult, ProviderError>;
}

pub use crate::learning::usage::{UsageCandidate, UsageFinding, UsageOutcome};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageReviewRequest {
    pub answered_question: String,
    pub transcript: String,
    pub candidates: Vec<UsageCandidate>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageReviewResponse {
    pub findings: Vec<UsageFinding>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UsageBatchAnswer {
    pub sequence: usize,
    pub request: UsageReviewRequest,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UsageBatchResult {
    pub sequence: usize,
    pub response: UsageReviewResponse,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoachingAnswer {
    pub sequence: usize,
    pub question: String,
    pub transcript: String,
    pub habits: Vec<String>,
    pub is_star_checked: bool,
    pub goal_points: Vec<GoalPointPrompt>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoachedAnswer {
    pub sequence: usize,
    pub feedback: TurnFeedback,
}

const MIN_REWRITE_CHARS: usize = 600;
const MAX_REWRITE_CHARS: usize = 4_000;
const REWRITE_TO_ANSWER_RATIO: usize = 2;

pub fn max_rewrite_chars(transcript: &str) -> usize {
    (transcript.trim().chars().count() * REWRITE_TO_ANSWER_RATIO)
        .clamp(MIN_REWRITE_CHARS, MAX_REWRITE_CHARS)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, ts_rs::TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct TurnFeedback {
    pub focus_feedback: Vec<FocusFeedback>,
    pub b2_rewrite: String,
    #[serde(default)]
    pub upgrades: Vec<Upgrade>,
    #[serde(default)]
    pub gaps: Vec<Gap>,
    #[serde(default)]
    pub words_to_take: Vec<WordToTake>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub star: Option<StarCheck>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub goal: Option<GoalCoverage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct GoalCoverage {
    pub met: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GoalPointPrompt {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RolePlayScene {
    pub role: String,
    pub situation: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum StarPart {
    Situation,
    Task,
    Action,
    Result,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct StarCheck {
    pub missing: Vec<StarPart>,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct Upgrade {
    pub original: String,
    pub improved: String,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct Gap {
    pub original: String,
    pub word: String,
    pub meaning: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct WordToTake {
    pub phrase: String,
    pub meaning: String,
    pub example: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct PhraseCheck {
    pub phrase: String,
    pub said: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct AttemptComparison {
    pub turn_sequence: usize,
    pub original_transcript: String,
    pub retry_transcript: String,
    pub target: String,
    #[serde(default)]
    pub words_to_take: Vec<PhraseCheck>,
    #[serde(default)]
    pub corrections: Vec<PhraseCheck>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct FocusFeedback {
    pub category: FocusCategory,
    pub original: String,
    pub improved: String,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FocusCategory {
    Grammar,
    Vocabulary,
    Coherence,
    Interaction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
pub struct ConversationContext {
    pub opening_question: String,
    pub recent_turns: Vec<ContextTurn>,
    pub latest_transcript: String,
    pub learning_targets: Vec<LearningPromptTarget>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub earlier_answers: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub asked_questions: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<crate::personal_profile::PersonalProfile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub question_style_hint: String,
    #[serde(skip)]
    pub eva_style: EvaStyle,
    #[serde(skip)]
    pub correction_allowed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interview: Option<InterviewDirective>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub talk_phrases: Vec<TalkPhrase>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct InterviewProgress {
    pub question_number: usize,
    pub question_total: usize,
    pub is_finished: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InterviewMove {
    FollowUp,
    NextQuestion,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InterviewDirective {
    pub step: InterviewMove,
    pub question: String,
    pub question_number: usize,
    pub question_total: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<RolePlayScene>,
}

pub const MAX_LEARNING_TARGETS: usize = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LearningPromptTarget {
    pub kind: String,
    pub cue: String,
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ContextTurn {
    pub learner: String,
    pub assistant_reply: String,
    pub assistant_question: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct ConversationTurn {
    pub spoken_reply: String,
    pub question: Option<String>,
    pub session_phase: String,
    pub is_complete: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub provider_latency_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub first_token_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub answered_by: Option<AnsweredBy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub interview: Option<InterviewProgress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub phrase_hint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub phrases: Option<Vec<TalkPhrase>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub corrected_words: Option<String>,
}

impl ConversationTurn {
    pub fn reply_time_ms(&self) -> Option<u64> {
        self.first_token_ms.or(self.provider_latency_ms)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ProviderErrorCode {
    Unavailable,
    Unauthorized,
    RateLimited,
    Timeout,
    Cancelled,
    InvalidOutput,
    ProcessFailed,
    InvalidRequest,
    Busy,
    InvalidSession,
    DatabaseError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ReplyStage {
    Envelope,
    Schema,
    Content,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct ProviderError {
    pub code: ProviderErrorCode,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reply_stage: Option<ReplyStage>,
}

impl ProviderError {
    pub fn new(code: ProviderErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            reply_stage: None,
        }
    }
}

pub(crate) fn cancelled_reply() -> ProviderError {
    ProviderError::new(
        ProviderErrorCode::Cancelled,
        "The reply was interrupted. Continue speaking when ready.",
    )
}

#[cfg(test)]
mod timing_tests {
    use super::*;

    #[test]
    fn the_on_device_backup_starts_after_two_seconds_without_a_word() {
        assert_eq!(APPLE_BACKUP_AFTER, Duration::from_secs(2));
    }

    #[test]
    fn provider_boundary_adds_latency_and_first_token_time_to_the_returned_turn() {
        let mut forwarded = Vec::new();
        let turn = measure_turn(&mut |text| forwarded.push(text.to_string()), |forward| {
            forward("I see.");
            Ok(ConversationTurn {
                interview: None,
                spoken_reply: "I see.".into(),
                question: Some("Why?".into()),
                session_phase: "active".into(),
                is_complete: false,
                provider_latency_ms: None,
                first_token_ms: None,
                answered_by: None,
                phrase_hint: None,
                phrases: None,
                corrected_words: None,
            })
        })
        .unwrap();

        assert_eq!(forwarded, ["I see."]);
        assert!(turn.provider_latency_ms.is_some());
        assert!(turn.first_token_ms.is_some());
        assert!(serde_json::to_value(&turn)
            .unwrap()
            .get("provider_latency_ms")
            .is_some());
    }
}
