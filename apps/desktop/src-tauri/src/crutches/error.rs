use crate::core::{IpcError, IpcErrorCode};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CrutchError {
    #[error("could not {operation} crutch phrases")]
    Storage {
        operation: &'static str,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("the background judge failed")]
    JudgeFailed,
}

impl CrutchError {
    pub fn storage(
        operation: &'static str,
    ) -> impl FnOnce(rusqlite::Error) -> Self + Copy + 'static {
        move |source| Self::Storage {
            operation,
            source: Box::new(source),
        }
    }
}

impl From<CrutchError> for IpcError {
    fn from(error: CrutchError) -> Self {
        match error {
            CrutchError::Storage { .. } => Self::new(
                IpcErrorCode::DatabaseError,
                "Could not read your phrase of the week from this Mac. Please retry.",
            ),
            CrutchError::JudgeFailed => Self::new(
                IpcErrorCode::ProcessFailed,
                "Could not check your phrases right now. Please retry later.",
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_failures_map_to_a_database_error_without_internal_details() {
        let error = CrutchError::Storage {
            operation: "read",
            source: Box::new(std::io::Error::other("/Users/someone/db.sqlite3")),
        };
        let ipc = IpcError::from(error);
        assert_eq!(ipc.code, IpcErrorCode::DatabaseError);
        assert!(!ipc.message.contains("/Users"));
    }

    #[test]
    fn a_failed_judge_is_a_process_failure() {
        assert_eq!(
            IpcError::from(CrutchError::JudgeFailed).code,
            IpcErrorCode::ProcessFailed
        );
    }
}
