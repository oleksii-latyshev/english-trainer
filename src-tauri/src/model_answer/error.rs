use crate::core::{IpcError, IpcErrorCode};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ModelAnswerError {
    #[error("could not {operation} the model answer")]
    Storage {
        operation: &'static str,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("could not read the phrases of the day: {0}")]
    Phrases(String),
    #[error("today's model answer is not ready")]
    NotReady,
    #[error("that sentence is not in the model answer")]
    UnknownSentence,
}

impl From<ModelAnswerError> for IpcError {
    fn from(error: ModelAnswerError) -> Self {
        match error {
            ModelAnswerError::Storage { .. } => Self::new(
                IpcErrorCode::DatabaseError,
                "Could not read or save today's model answer on this Mac. Please retry.",
            ),
            ModelAnswerError::Phrases(_) => Self::new(
                IpcErrorCode::DatabaseError,
                "Could not read today's phrases. Please retry.",
            ),
            ModelAnswerError::NotReady => Self::new(
                IpcErrorCode::InvalidRequest,
                "Today's model answer is not ready yet.",
            ),
            ModelAnswerError::UnknownSentence => Self::new(
                IpcErrorCode::InvalidRequest,
                "That sentence is not part of today's model answer.",
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_failures_map_to_a_database_error_without_internal_details() {
        let ipc = IpcError::from(ModelAnswerError::Storage {
            operation: "save",
            source: Box::new(std::io::Error::other("/Users/someone/db.sqlite3")),
        });
        assert_eq!(ipc.code, IpcErrorCode::DatabaseError);
        assert!(!ipc.message.contains("/Users"));
    }

    #[test]
    fn a_check_on_a_missing_answer_or_bad_index_is_an_invalid_request() {
        for error in [
            ModelAnswerError::NotReady,
            ModelAnswerError::UnknownSentence,
        ] {
            assert_eq!(IpcError::from(error).code, IpcErrorCode::InvalidRequest);
        }
    }
}
