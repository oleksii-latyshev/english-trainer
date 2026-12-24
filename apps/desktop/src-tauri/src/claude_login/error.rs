use crate::core::{IpcError, IpcErrorCode};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ClaudeLoginError {
    #[error("could not create a temporary workspace")]
    Workspace,
}

impl From<ClaudeLoginError> for IpcError {
    fn from(error: ClaudeLoginError) -> Self {
        match error {
            ClaudeLoginError::Workspace => Self::new(
                IpcErrorCode::Unavailable,
                "Could not check the Claude Code sign-in right now.",
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_workspace_failure_is_reported_as_unavailable() {
        let error = IpcError::from(ClaudeLoginError::Workspace);
        assert_eq!(error.code, IpcErrorCode::Unavailable);
    }
}
