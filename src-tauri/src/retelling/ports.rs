use super::{domain::RetellRoundInput, error::RetellingError};

pub trait RetellStore: Send + Sync {
    fn save(&self, prompt: &str, rounds: &[RetellRoundInput]) -> Result<u64, RetellingError>;
    fn add_reviewed_round(&self, session_id: u64) -> Result<bool, RetellingError>;
}
