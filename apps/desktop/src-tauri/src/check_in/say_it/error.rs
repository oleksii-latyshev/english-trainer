use crate::core::{IpcError, IpcErrorCode};
use crate::learning::LearningError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SayItError {
    #[error("could not {operation} the say-it prompts")]
    Storage {
        operation: &'static str,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("could not update the phrase review")]
    Memory(#[source] LearningError),
    #[error("could not write a sentence")]
    GenerationFailed,
    #[error("could not check the sentence")]
    CheckFailed,
    #[error("the answer is empty")]
    EmptyAnswer,
    #[error("that prompt is not waiting for an answer")]
    UnknownPrompt,
}

impl SayItError {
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

impl From<SayItError> for IpcError {
    fn from(error: SayItError) -> Self {
        match error {
            SayItError::Storage { .. } => Self::new(
                IpcErrorCode::DatabaseError,
                "Could not read or save say-it prompts on this Mac. Please retry.",
            ),
            SayItError::Memory(error) => Self::from(error),
            SayItError::GenerationFailed => Self::new(
                IpcErrorCode::ProcessFailed,
                "Could not write a sentence for you right now. Try again in a moment.",
            ),
            SayItError::CheckFailed => Self::new(
                IpcErrorCode::ProcessFailed,
                "Could not check your sentence right now. Try again.",
            ),
            SayItError::EmptyAnswer => Self::new(
                IpcErrorCode::InvalidRequest,
                "Write or say your sentence first.",
            ),
            SayItError::UnknownPrompt => Self::new(
                IpcErrorCode::InvalidRequest,
                "That sentence is not waiting for an answer. Ask for another one.",
            ),
        }
    }
}
