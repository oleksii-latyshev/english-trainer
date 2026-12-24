use crate::core::{IpcError, IpcErrorCode};
use crate::learning::LearningError;
use crate::translation::TranslationError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DailyPhrasesError {
    #[error("could not {operation} the phrases of the day")]
    Storage {
        operation: &'static str,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("could not read the {what} behind the phrases of the day")]
    Source {
        what: &'static str,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("could not save a phrase to Memory")]
    Memory(#[source] LearningError),
    #[error("could not translate a Build sentence")]
    Translation(#[source] TranslationError),
    #[error("the phrases of the day were not started")]
    NotStarted,
    #[error("phrase {0} is not in today's set")]
    PhraseNotFound(u32),
    #[error("that is not the next step")]
    NotNextStep,
    #[error("the answer is empty")]
    EmptyAnswer,
}

impl DailyPhrasesError {
    pub fn storage(
        operation: &'static str,
    ) -> impl FnOnce(rusqlite::Error) -> Self + Copy + 'static {
        move |source| Self::Storage {
            operation,
            source: Box::new(source),
        }
    }

    pub fn source(
        what: &'static str,
    ) -> impl FnOnce(Box<dyn std::error::Error + Send + Sync>) -> Self {
        move |source| Self::Source { what, source }
    }
}

impl From<DailyPhrasesError> for IpcError {
    fn from(error: DailyPhrasesError) -> Self {
        match error {
            DailyPhrasesError::Storage { .. } | DailyPhrasesError::Source { .. } => Self::new(
                IpcErrorCode::DatabaseError,
                "Could not read or save today's phrases on this Mac. Please retry.",
            ),
            DailyPhrasesError::Memory(error) => Self::from(error),
            DailyPhrasesError::Translation(error) => Self::from(error),
            DailyPhrasesError::NotStarted => Self::new(
                IpcErrorCode::InvalidRequest,
                "Today's phrases have not been opened yet.",
            ),
            DailyPhrasesError::PhraseNotFound(_) => Self::new(
                IpcErrorCode::InvalidRequest,
                "That phrase is not in today's set.",
            ),
            DailyPhrasesError::NotNextStep => Self::new(
                IpcErrorCode::InvalidRequest,
                "That is not the next step of today's phrases.",
            ),
            DailyPhrasesError::EmptyAnswer => Self::new(
                IpcErrorCode::InvalidRequest,
                "Write or say your answer first.",
            ),
        }
    }
}
