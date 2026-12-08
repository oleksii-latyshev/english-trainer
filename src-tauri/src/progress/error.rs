use super::domain::PACE_TARGET_RANGE;
use crate::core::{IpcError, IpcErrorCode};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProgressError {
    #[error("could not {operation} the weekly progress")]
    Storage {
        operation: &'static str,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("a pace target of {words_per_minute} words per minute is out of range")]
    PaceTargetOutOfRange { words_per_minute: u32 },
}

impl From<ProgressError> for IpcError {
    fn from(error: ProgressError) -> Self {
        match error {
            ProgressError::Storage { .. } => Self::new(
                IpcErrorCode::DatabaseError,
                "Could not read the weekly progress saved on this Mac. Please retry.",
            ),
            ProgressError::PaceTargetOutOfRange { .. } => Self::new(
                IpcErrorCode::InvalidRequest,
                format!(
                    "Pick a pace target between {} and {} words per minute.",
                    PACE_TARGET_RANGE.start(),
                    PACE_TARGET_RANGE.end()
                ),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_failures_map_to_a_database_error_without_internal_details() {
        let error = ProgressError::Storage {
            operation: "read",
            source: Box::new(std::io::Error::other("/Users/someone/db.sqlite3")),
        };
        let ipc = IpcError::from(error);
        assert_eq!(ipc.code, IpcErrorCode::DatabaseError);
        assert!(!ipc.message.contains("/Users"));
    }
}
