use crate::crutches::domain::prompt::{judge_prompt, JudgeRequest, SCHEMA};
use crate::crutches::error::CrutchError;
use crate::crutches::ports::CrutchJudge;
use crate::providers::run_background_json;
use serde_json::Value;

pub struct ClaudeCrutchJudge;

impl CrutchJudge for ClaudeCrutchJudge {
    fn judge(&self, requests: &[JudgeRequest]) -> Result<Value, CrutchError> {
        run_background_json(&judge_prompt(requests), SCHEMA).map_err(|_| CrutchError::JudgeFailed)
    }
}
