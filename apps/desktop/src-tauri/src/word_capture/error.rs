use crate::core::{IpcError, IpcErrorCode};
use crate::learning::LearningError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WordCaptureError {
    #[error("could not {operation} word capture settings")]
    Storage {
        operation: &'static str,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("the shortcut is not a modifier and one key")]
    InvalidShortcut,
    #[error("the shortcut could not be registered")]
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    ShortcutTaken,
    #[error("word capture is not available on this computer")]
    Unsupported,
    #[error(transparent)]
    Learning(#[from] LearningError),
}

impl WordCaptureError {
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

impl From<WordCaptureError> for IpcError {
    fn from(error: WordCaptureError) -> Self {
        match error {
            WordCaptureError::Storage { .. } => Self::new(
                IpcErrorCode::DatabaseError,
                "Could not read or save the shortcut settings on this Mac. Please retry.",
            ),
            WordCaptureError::InvalidShortcut => Self::new(
                IpcErrorCode::InvalidRequest,
                "Use Control, Option or Command with one letter, digit or Space.",
            ),
            WordCaptureError::ShortcutTaken => Self::new(
                IpcErrorCode::Busy,
                "Another app already uses this shortcut. Choose another one.",
            ),
            WordCaptureError::Unsupported => Self::new(
                IpcErrorCode::Unavailable,
                "Saving words from other apps works on macOS only.",
            ),
            WordCaptureError::Learning(error) => error.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_failures_hide_internal_details() {
        let error = WordCaptureError::storage("read")(std::io::Error::other("/Users/someone/x"));
        let ipc = IpcError::from(error);
        assert_eq!(ipc.code, IpcErrorCode::DatabaseError);
        assert!(!ipc.message.contains("/Users"));
    }
}
