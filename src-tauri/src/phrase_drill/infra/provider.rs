use crate::phrase_drill::domain::content::RawBatch;
use crate::phrase_drill::domain::phrase::DrillPhrase;
use crate::phrase_drill::domain::prompt::{drill_prompt, SCHEMA};
use crate::phrase_drill::error::DrillProviderError;
use crate::phrase_drill::ports::DrillProvider;
use crate::providers::{run_background_json, ProviderErrorCode};

pub struct BackgroundDrillProvider;

impl DrillProvider for BackgroundDrillProvider {
    fn generate(&self, phrases: &[DrillPhrase]) -> Result<RawBatch, DrillProviderError> {
        let payload = run_background_json(&drill_prompt(phrases), SCHEMA).map_err(|error| {
            if error.code == ProviderErrorCode::RateLimited {
                DrillProviderError::QuotaExhausted
            } else {
                DrillProviderError::Failed
            }
        })?;
        serde_json::from_value(payload).map_err(|_| DrillProviderError::Failed)
    }
}
