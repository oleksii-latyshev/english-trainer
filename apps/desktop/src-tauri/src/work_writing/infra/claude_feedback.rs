use crate::providers::run_background_json;
use crate::work_writing::{error::WorkWritingError, ports::FeedbackModel};
use serde_json::Value;

pub struct ClaudeFeedbackModel;

impl FeedbackModel for ClaudeFeedbackModel {
    fn review(&self, prompt: &str, schema: &str) -> Result<Value, WorkWritingError> {
        run_background_json(prompt, schema).map_err(|_| WorkWritingError::CheckFailed)
    }
}
