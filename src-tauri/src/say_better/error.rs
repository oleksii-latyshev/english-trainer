use crate::core::{IpcError, IpcErrorCode};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SayBetterError {
    #[error("could not {operation} say-it-better reviews")]
    Storage {
        operation: &'static str,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("nothing to say better right now")]
    NothingToPractice,
    #[error("that answer is not due")]
    NotDue,
    #[error("the answer is empty or too long")]
    InvalidAnswer,
    #[error("that answer cannot be rehearsed")]
    NotRehearsable,
    #[error("unknown rehearsal pass")]
    UnknownPass,
}

impl SayBetterError {
    pub fn storage(
        operation: &'static str,
    ) -> impl FnOnce(rusqlite::Error) -> Self + Copy + 'static {
        move |source| Self::Storage {
            operation,
            source: Box::new(source),
        }
    }
}

impl From<SayBetterError> for IpcError {
    fn from(error: SayBetterError) -> Self {
        match error {
            SayBetterError::Storage { .. } => Self::new(
                IpcErrorCode::DatabaseError,
                "Could not read or save your earlier answers on this Mac. Please retry.",
            ),
            SayBetterError::NothingToPractice => Self::new(
                IpcErrorCode::InvalidRequest,
                "No earlier answers are waiting right now.",
            ),
            SayBetterError::NotDue => Self::new(
                IpcErrorCode::InvalidRequest,
                "That answer is already done for today.",
            ),
            SayBetterError::InvalidAnswer => {
                Self::new(IpcErrorCode::InvalidRequest, "Say your answer first.")
            }
            SayBetterError::NotRehearsable => Self::new(
                IpcErrorCode::InvalidRequest,
                "That answer cannot be rehearsed.",
            ),
            SayBetterError::UnknownPass => {
                Self::new(IpcErrorCode::InvalidRequest, "That pass does not exist.")
            }
        }
    }
}
