use crate::check_in::say_it::domain::{check, generation};
use crate::check_in::say_it::error::SayItError;
use crate::check_in::say_it::ports::SentenceWriter;
use crate::providers::run_background_json;
use serde_json::Value;

pub struct ClaudeSentenceWriter;

impl SentenceWriter for ClaudeSentenceWriter {
    fn generate(&self, prompt: &str) -> Result<Value, SayItError> {
        run_background_json(prompt, generation::SCHEMA).map_err(|_| SayItError::GenerationFailed)
    }

    fn check(&self, prompt: &str) -> Result<Value, SayItError> {
        run_background_json(prompt, check::SCHEMA).map_err(|_| SayItError::CheckFailed)
    }
}
