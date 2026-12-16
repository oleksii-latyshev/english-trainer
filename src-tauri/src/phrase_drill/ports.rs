use super::domain::content::{DrillContent, RawBatch};
use super::domain::phrase::DrillPhrase;
use super::domain::run::{DrillRecord, DrillState, StepAttempt};
use super::domain::translation::PhraseTranslation;
use super::error::{DrillProviderError, PhraseDrillError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionWork {
    pub session_id: u64,
    pub phrases: Vec<DrillPhrase>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrillSave {
    pub phrase: DrillPhrase,
    pub content: Option<DrillContent>,
}

pub trait DrillStore: Send + Sync {
    fn next_work(&self, since_ms: i64) -> Result<Option<SessionWork>, PhraseDrillError>;
    fn phrase_count(&self, session_id: u64) -> Result<Option<usize>, PhraseDrillError>;
    fn save(
        &self,
        session_id: u64,
        drills: &[DrillSave],
        now_ms: i64,
    ) -> Result<(), PhraseDrillError>;
    fn drills(&self, session_id: u64) -> Result<Vec<DrillRecord>, PhraseDrillError>;
    fn attempts(&self, session_id: u64) -> Result<Vec<StepAttempt>, PhraseDrillError>;
    fn record_attempt(
        &self,
        session_id: u64,
        attempt: &StepAttempt,
    ) -> Result<(), PhraseDrillError>;
    fn ready_sessions(&self, since_ms: i64) -> Result<Vec<u64>, PhraseDrillError>;
    fn reset_failed(&self, session_id: u64, now_ms: i64) -> Result<usize, PhraseDrillError>;
    fn translation(
        &self,
        session_id: u64,
        phrase_key: &str,
    ) -> Result<Option<PhraseTranslation>, PhraseDrillError>;
    fn save_translation(
        &self,
        session_id: u64,
        phrase_key: &str,
        translation: &PhraseTranslation,
    ) -> Result<(), PhraseDrillError>;
}

pub trait PhraseTranslator: Send + Sync {
    fn native_language(&self) -> Result<String, PhraseDrillError>;
    fn translate(
        &self,
        phrase: &str,
        context: &str,
        native_language: &str,
    ) -> Result<String, PhraseDrillError>;
}

pub trait DrillProvider: Send + Sync {
    fn generate(&self, phrases: &[DrillPhrase]) -> Result<RawBatch, DrillProviderError>;
}

pub trait DrillNotifier: Send + Sync {
    fn changed(&self, session_id: u64, state: DrillState);
}

pub trait DrillKick: Send + Sync {
    fn kick(&self);
}

pub trait Clock: Send + Sync {
    fn now_ms(&self) -> i64;
}
