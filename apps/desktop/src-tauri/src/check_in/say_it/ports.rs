use super::domain::{
    prompt::{CachedPrompt, NewPrompt},
    targets::{Candidates, TargetKey},
};
use super::error::SayItError;
use crate::learning::ReviewResponse;
use crate::mistakes::domain::practice::InputKind;
use crate::personal_profile::PersonalProfile;
use serde_json::Value;

pub trait LearnerContext: Send + Sync {
    fn today(&self) -> Result<String, SayItError>;
    fn native_language(&self) -> Result<String, SayItError>;
    fn profile(&self) -> PersonalProfile;
}

pub trait TargetSource: Send + Sync {
    fn candidates(&self, today: &str) -> Result<Candidates, SayItError>;
}

pub trait PromptStore: Send + Sync {
    fn unanswered(&self) -> Result<Vec<CachedPrompt>, SayItError>;
    fn find_unanswered(&self, id: u64) -> Result<Option<CachedPrompt>, SayItError>;
    fn made_on(&self, day: &str) -> Result<Vec<TargetKey>, SayItError>;
    fn add(&self, prompts: &[NewPrompt]) -> Result<(), SayItError>;
    fn remove(&self, ids: &[u64]) -> Result<(), SayItError>;
    fn mark_answered(
        &self,
        id: u64,
        passed: bool,
        input: InputKind,
        now_ms: i64,
    ) -> Result<(), SayItError>;
}

pub trait SentenceWriter: Send + Sync {
    fn generate(&self, prompt: &str) -> Result<Value, SayItError>;
    fn check(&self, prompt: &str) -> Result<Value, SayItError>;
}

pub trait PhraseReviewer: Send + Sync {
    fn review(&self, card_id: u64, response: ReviewResponse) -> Result<(), SayItError>;
}
