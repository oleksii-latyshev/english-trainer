use crate::core::{IpcError, IpcErrorCode};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PhraseDrillError {
    #[error("could not {operation} phrase drills")]
    Storage {
        operation: &'static str,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("there is no phrase drill to practise")]
    NotFound,
    #[error("that is not the next step of the drill")]
    NotNextStep,
    #[error("the answer is empty or too long")]
    InvalidAnswer,
    #[error("the phrase could not be translated")]
    Translation(#[source] crate::translation::TranslationError),
}

impl PhraseDrillError {
    pub fn storage(
        operation: &'static str,
    ) -> impl FnOnce(rusqlite::Error) -> Self + Copy + 'static {
        move |source| Self::Storage {
            operation,
            source: Box::new(source),
        }
    }

    pub fn session(
        operation: &'static str,
    ) -> impl FnOnce(crate::conversation::error::ConversationError) -> Self + Copy + 'static {
        move |source| Self::Storage {
            operation,
            source: Box::new(source),
        }
    }
}

impl From<PhraseDrillError> for IpcError {
    fn from(error: PhraseDrillError) -> Self {
        match error {
            PhraseDrillError::Storage { .. } => Self::new(
                IpcErrorCode::DatabaseError,
                "Could not read or save your phrases on this Mac. Please retry.",
            ),
            PhraseDrillError::NotFound => Self::new(
                IpcErrorCode::InvalidRequest,
                "There are no phrases to practise right now.",
            ),
            PhraseDrillError::NotNextStep => Self::new(
                IpcErrorCode::InvalidRequest,
                "That step is not the next one. Reopen the drill.",
            ),
            PhraseDrillError::InvalidAnswer => Self::new(
                IpcErrorCode::InvalidRequest,
                "Write or say your answer first.",
            ),
            PhraseDrillError::Translation(error) => Self::from(error),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrillProviderError {
    QuotaExhausted,
    Failed,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_failures_hide_internal_details() {
        let ipc = IpcError::from(PhraseDrillError::Storage {
            operation: "read",
            source: Box::new(std::io::Error::other("/Users/someone/db.sqlite3")),
        });
        assert_eq!(ipc.code, IpcErrorCode::DatabaseError);
        assert!(!ipc.message.contains("/Users"));
    }

    #[test]
    fn a_wrong_step_is_an_invalid_request() {
        let ipc = IpcError::from(PhraseDrillError::NotNextStep);
        assert_eq!(ipc.code, IpcErrorCode::InvalidRequest);
    }
}
