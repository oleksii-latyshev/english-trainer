use super::{domain::WorkProfile, error::WorkWritingError};
use serde_json::Value;

pub trait WorkStore: Send + Sync {
    fn profile(&self) -> WorkProfile;
}

pub trait FeedbackModel: Send + Sync {
    fn review(&self, prompt: &str, schema: &str) -> Result<Value, WorkWritingError>;
}
