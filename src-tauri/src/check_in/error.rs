use crate::core::{IpcError, IpcErrorCode};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CheckInError {
    #[error("could not {operation} check-ins")]
    Storage {
        operation: &'static str,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("check-in settings are out of range")]
    InvalidSettings,
    #[error("unknown construction")]
    UnknownConstruction,
    #[error("empty answer")]
    EmptyAnswer,
    #[error("self-talk review failed")]
    CoachFailed,
}

impl CheckInError {
    pub fn storage<E>(operation: &'static str) -> impl FnOnce(E) -> Self
    where
        E: std::error::Error + Send + Sync + 'static,
    {
        move |source| Self::Storage {
            operation,
            source: Box::new(source),
        }
    }
}

impl From<CheckInError> for IpcError {
    fn from(error: CheckInError) -> Self {
        match error {
            CheckInError::Storage { .. } => Self::new(
                IpcErrorCode::DatabaseError,
                "Could not read or save check-ins on this Mac. Please retry.",
            ),
            CheckInError::InvalidSettings => Self::new(
                IpcErrorCode::InvalidRequest,
                "Quiet hours must be times within one day.",
            ),
            CheckInError::UnknownConstruction => Self::new(
                IpcErrorCode::InvalidRequest,
                "That construction is not available. Open the panel again.",
            ),
            CheckInError::EmptyAnswer => Self::new(
                IpcErrorCode::NoSpeech,
                "Eva didn't catch a sentence. Try saying it again.",
            ),
            CheckInError::CoachFailed => Self::new(
                IpcErrorCode::ProcessFailed,
                "Eva couldn't look at this one. Check that Claude Code is installed, then try again.",
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_failures_map_to_a_database_error_without_internal_details() {
        let error = CheckInError::storage("read")(std::io::Error::other("/Users/someone/x.json"));
        let ipc = IpcError::from(error);
        assert_eq!(ipc.code, IpcErrorCode::DatabaseError);
        assert!(!ipc.message.contains("/Users"));
    }
}
