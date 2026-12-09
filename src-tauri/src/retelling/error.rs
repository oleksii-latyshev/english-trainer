use crate::core::{IpcError, IpcErrorCode};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RetellingError {
    #[error("could not {operation} the retelling")]
    Storage {
        operation: &'static str,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("a retelling has one or three rounds")]
    WrongRoundCount,
    #[error("the retelling was not found")]
    UnknownRetelling,
}

impl From<RetellingError> for IpcError {
    fn from(error: RetellingError) -> Self {
        match error {
            RetellingError::Storage { .. } => Self::new(
                IpcErrorCode::DatabaseError,
                "Could not save your retelling on this Mac. Please retry.",
            ),
            RetellingError::WrongRoundCount => Self::new(
                IpcErrorCode::InvalidRequest,
                "A retelling has one or three rounds. Start it again.",
            ),
            RetellingError::UnknownRetelling => Self::new(
                IpcErrorCode::InvalidSession,
                "That retelling is no longer saved.",
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_failures_map_to_a_database_error_without_internal_details() {
        let error = RetellingError::Storage {
            operation: "save",
            source: Box::new(std::io::Error::other("/Users/someone/db.sqlite3")),
        };
        let ipc = IpcError::from(error);
        assert_eq!(ipc.code, IpcErrorCode::DatabaseError);
        assert!(!ipc.message.contains("/Users"));
    }

    #[test]
    fn a_missing_retelling_is_an_invalid_session() {
        let ipc = IpcError::from(RetellingError::UnknownRetelling);
        assert_eq!(ipc.code, IpcErrorCode::InvalidSession);
    }
}
