use crate::crutches::domain::prompt::{judge_prompt, JudgeRequest, SCHEMA};
use crate::crutches::domain::shape::{shape_prompt, ShapeSource, SCHEMA as SHAPE_SCHEMA};
use crate::crutches::error::CrutchError;
use crate::crutches::ports::CrutchJudge;
use crate::providers::run_background_json;
use serde_json::Value;

pub struct ClaudeCrutchJudge;

impl CrutchJudge for ClaudeCrutchJudge {
    fn judge(
        &self,
        requests: &[JudgeRequest],
        native_language: &str,
    ) -> Result<Value, CrutchError> {
        run_background_json(&judge_prompt(requests, native_language), SCHEMA)
            .map_err(|_| CrutchError::JudgeFailed)
    }

    fn shape(&self, source: &ShapeSource) -> Result<Value, CrutchError> {
        run_background_json(&shape_prompt(source), SHAPE_SCHEMA)
            .map_err(|_| CrutchError::JudgeFailed)
    }
}
