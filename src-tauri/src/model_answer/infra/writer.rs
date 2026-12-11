use crate::model_answer::{
    domain::{
        prompt::{answer_prompt, SCHEMA},
        AnswerPhrase, WriteFailure,
    },
    ports::ModelAnswerWriter,
};
use crate::providers::{run_background_json, ProviderErrorCode};
use serde::Deserialize;

#[derive(Deserialize)]
struct RawAnswer {
    sentences: Vec<String>,
}

pub struct BackgroundAnswerWriter;

impl ModelAnswerWriter for BackgroundAnswerWriter {
    fn write(&self, question: &str, phrases: &[AnswerPhrase]) -> Result<Vec<String>, WriteFailure> {
        let payload =
            run_background_json(&answer_prompt(question, phrases), SCHEMA).map_err(|error| {
                crate::diagnostics::log(
                    "model_answer",
                    format_args!(
                        "Writing the model answer failed ({:?}): {}",
                        error.code, error.message
                    ),
                );
                failure_of(error.code)
            })?;
        serde_json::from_value::<RawAnswer>(payload)
            .map(|raw| raw.sentences)
            .map_err(|_| WriteFailure::Other)
    }
}

fn failure_of(code: ProviderErrorCode) -> WriteFailure {
    match code {
        ProviderErrorCode::RateLimited => WriteFailure::Quota,
        ProviderErrorCode::Unauthorized => WriteFailure::SignedOut,
        ProviderErrorCode::Unavailable => WriteFailure::Unavailable,
        ProviderErrorCode::Timeout => WriteFailure::Timeout,
        _ => WriteFailure::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_codes_become_short_reasons() {
        assert_eq!(
            failure_of(ProviderErrorCode::RateLimited),
            WriteFailure::Quota
        );
        assert_eq!(
            failure_of(ProviderErrorCode::Unauthorized),
            WriteFailure::SignedOut
        );
        assert_eq!(
            failure_of(ProviderErrorCode::ProcessFailed),
            WriteFailure::Other
        );
    }
}
