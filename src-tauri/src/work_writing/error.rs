use crate::core::{IpcError, IpcErrorCode};
use thiserror::Error;

#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum WorkWritingError {
    #[error("the message is too short to check")]
    DraftTooShort,
    #[error("the message is too long to check")]
    DraftTooLong,
    #[error("the feedback could not be produced")]
    CheckFailed,
}

impl From<WorkWritingError> for IpcError {
    fn from(error: WorkWritingError) -> Self {
        match error {
            WorkWritingError::DraftTooShort => Self::new(
                IpcErrorCode::InvalidRequest,
                "Write at least a few words before checking.",
            ),
            WorkWritingError::DraftTooLong => Self::new(
                IpcErrorCode::InvalidRequest,
                "That message is too long to check. Shorten it and try again.",
            ),
            WorkWritingError::CheckFailed => Self::new(
                IpcErrorCode::Unavailable,
                "Could not check your message right now. Your draft is kept. Please try again.",
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_problems_are_invalid_requests_and_a_failed_check_is_unavailable() {
        assert_eq!(
            IpcError::from(WorkWritingError::DraftTooShort).code,
            IpcErrorCode::InvalidRequest
        );
        assert_eq!(
            IpcError::from(WorkWritingError::DraftTooLong).code,
            IpcErrorCode::InvalidRequest
        );
        assert_eq!(
            IpcError::from(WorkWritingError::CheckFailed).code,
            IpcErrorCode::Unavailable
        );
    }
}
