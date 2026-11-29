use super::{
    domain::{AnsweredQuestion, RetellProfile, RetellRoundInput},
    error::RetellingError,
};

pub trait RetellStore: Send + Sync {
    fn save(&self, prompt: &str, rounds: &[RetellRoundInput]) -> Result<u64, RetellingError>;
    fn add_reviewed_round(&self, session_id: u64) -> Result<bool, RetellingError>;
    fn answered_questions(&self, since_ms: i64) -> Result<Vec<AnsweredQuestion>, RetellingError>;
    fn profile(&self) -> Result<RetellProfile, RetellingError>;
    fn retold_prompts(&self, since_ms: i64) -> Result<Vec<String>, RetellingError>;
}
