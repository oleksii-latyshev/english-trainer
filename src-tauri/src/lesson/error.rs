use super::domain::StepError;
use crate::core::{IpcError, IpcErrorCode};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LessonError {
    #[error("could not {operation} the lesson")]
    Storage {
        operation: &'static str,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("could not prepare the lesson: {0}")]
    Source(String),
    #[error("there is no lesson started today")]
    NoLessonToday,
    #[error(transparent)]
    Step(#[from] StepError),
}

impl From<LessonError> for IpcError {
    fn from(error: LessonError) -> Self {
        match error {
            LessonError::Storage { .. } => Self::new(
                IpcErrorCode::DatabaseError,
                "Could not save today's lesson on this Mac. Please retry.",
            ),
            LessonError::Source(_) => Self::new(
                IpcErrorCode::DatabaseError,
                "Could not prepare today's lesson. Please retry.",
            ),
            LessonError::NoLessonToday => Self::new(
                IpcErrorCode::InvalidSession,
                "Today's lesson has not started yet. Start it from Talk.",
            ),
            LessonError::Step(StepError::NotCurrentStep) => Self::new(
                IpcErrorCode::InvalidRequest,
                "That step is not up next in today's lesson.",
            ),
            LessonError::Step(StepError::MissingEvidence) => Self::new(
                IpcErrorCode::InvalidRequest,
                "Finish the conversation or the retelling before moving on.",
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_failures_map_to_a_database_error_without_internal_details() {
        let error = LessonError::Storage {
            operation: "save",
            source: Box::new(std::io::Error::other("/Users/someone/db.sqlite3")),
        };
        let ipc = IpcError::from(error);
        assert_eq!(ipc.code, IpcErrorCode::DatabaseError);
        assert!(!ipc.message.contains("/Users"));
    }

    #[test]
    fn a_missing_lesson_is_an_invalid_session() {
        let ipc = IpcError::from(LessonError::NoLessonToday);
        assert_eq!(ipc.code, IpcErrorCode::InvalidSession);
    }

    #[test]
    fn step_mistakes_are_invalid_requests() {
        let ipc = IpcError::from(LessonError::from(StepError::NotCurrentStep));
        assert_eq!(ipc.code, IpcErrorCode::InvalidRequest);
    }
}
