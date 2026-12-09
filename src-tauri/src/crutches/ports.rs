use super::domain::counting::ConversationText;
use super::domain::prompt::JudgeRequest;
use super::domain::shape::ShapeSource;
use super::domain::target::TargetRecord;
use super::domain::verdict::Verdict;
use super::domain::view::AnswerShape;
use super::error::CrutchError;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTarget {
    pub phrase: String,
    pub from_session_id: u64,
    pub original_example: String,
    pub corrected_example: String,
    pub explanation: String,
}

pub trait CrutchStore: Send + Sync {
    fn conversations(&self, up_to_session_id: u64) -> Result<Vec<ConversationText>, CrutchError>;
    fn verdicts(&self) -> Result<Vec<Verdict>, CrutchError>;
    fn native_language(&self) -> Result<String, CrutchError>;
    fn save_verdicts(&self, verdicts: &[Verdict], now_ms: i64) -> Result<(), CrutchError>;
    fn targets(&self) -> Result<Vec<TargetRecord>, CrutchError>;
    fn start_target(&self, target: &NewTarget, now_ms: i64) -> Result<(), CrutchError>;
    fn complete_target(
        &self,
        target_id: u64,
        done_session_id: u64,
        now_ms: i64,
    ) -> Result<(), CrutchError>;
    fn connector_targets(&self) -> Result<Vec<TargetRecord>, CrutchError>;
    fn start_connector_target(
        &self,
        word: &str,
        from_session_id: u64,
        now_ms: i64,
    ) -> Result<(), CrutchError>;
    fn complete_connector_target(
        &self,
        target_id: u64,
        done_session_id: u64,
        now_ms: i64,
    ) -> Result<(), CrutchError>;
    fn shape_sources(&self, session_id: u64) -> Result<Vec<ShapeSource>, CrutchError>;
    fn answer_shape(&self, session_id: u64) -> Result<Option<AnswerShape>, CrutchError>;
    fn save_answer_shape(
        &self,
        session_id: u64,
        shape: &AnswerShape,
        now_ms: i64,
    ) -> Result<(), CrutchError>;
}

pub trait CrutchJudge: Send + Sync {
    fn judge(&self, requests: &[JudgeRequest], native_language: &str)
        -> Result<Value, CrutchError>;
    fn shape(&self, source: &ShapeSource) -> Result<Value, CrutchError>;
}
