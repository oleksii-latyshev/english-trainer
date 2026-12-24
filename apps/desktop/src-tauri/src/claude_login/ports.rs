use super::{domain::Reading, error::ClaudeLoginError};

pub trait StatusReader: Send + Sync {
    fn read(&self) -> Result<Reading, ClaudeLoginError>;
}
