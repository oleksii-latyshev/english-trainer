use crate::core::{IpcError, IpcErrorCode};
use thiserror::Error;

#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum VoiceError {
    #[error("the speech request is not valid")]
    InvalidRequest,
    #[error("the local voice is not installed or not ready")]
    Unavailable,
    #[error("the local voice is already rendering another phrase")]
    Busy,
    #[error("the local voice missed its deadline")]
    Timeout,
    #[error("the local voice process failed")]
    ProcessFailed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartFailure {
    NotInstalled,
    SpawnFailed { os_code: Option<i32> },
    PipesUnavailable,
    ExitedEarly { code: Option<i32>, stderr: String },
    StartupTimeout { stderr: String },
    WarmupFailed(VoiceError),
}

fn with_stderr(summary: String, stderr: &str) -> String {
    if stderr.is_empty() {
        summary
    } else {
        format!("{summary}. Helper said: {stderr}")
    }
}

fn exit_code_label(code: Option<i32>) -> String {
    code.map_or_else(
        || "an unknown exit status".to_owned(),
        |code| format!("exit code {code} ({:#010x})", code.cast_unsigned()),
    )
}

impl StartFailure {
    pub fn into_error(self) -> VoiceError {
        match self {
            Self::NotInstalled => VoiceError::Unavailable,
            Self::StartupTimeout { .. } | Self::WarmupFailed(VoiceError::Timeout) => {
                VoiceError::Timeout
            }
            Self::WarmupFailed(error) => error,
            Self::SpawnFailed { .. } | Self::PipesUnavailable | Self::ExitedEarly { .. } => {
                VoiceError::ProcessFailed
            }
        }
    }
}

impl std::fmt::Display for StartFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            Self::NotInstalled => "The local voice helper is not installed".to_owned(),
            Self::SpawnFailed {
                os_code: Some(code),
            } => {
                format!("The local voice helper could not be started (OS error {code})")
            }
            Self::SpawnFailed { os_code: None } => {
                "The local voice helper could not be started".to_owned()
            }
            Self::PipesUnavailable => "The local voice helper had no input or output".to_owned(),
            Self::ExitedEarly { code, stderr } => with_stderr(
                format!(
                    "The local voice helper stopped while loading with {}",
                    exit_code_label(*code)
                ),
                stderr,
            ),
            Self::StartupTimeout { stderr } => with_stderr(
                "The local voice helper did not finish loading in time".to_owned(),
                stderr,
            ),
            Self::WarmupFailed(VoiceError::Timeout) => {
                "The local voice loaded but its first phrase took too long".to_owned()
            }
            Self::WarmupFailed(_) => {
                "The local voice loaded but its first phrase failed".to_owned()
            }
        };
        formatter.write_str(&text)
    }
}

impl From<VoiceError> for IpcError {
    fn from(error: VoiceError) -> Self {
        let code = match error {
            VoiceError::InvalidRequest => IpcErrorCode::InvalidRequest,
            VoiceError::Unavailable => IpcErrorCode::Unavailable,
            VoiceError::Busy => IpcErrorCode::Busy,
            VoiceError::Timeout => IpcErrorCode::Timeout,
            VoiceError::ProcessFailed => IpcErrorCode::ProcessFailed,
        };
        Self::new(
            code,
            "Local voice could not play. Use the system voice or try again.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_failures_read_as_short_reasons_and_keep_their_error_kind() {
        let cases = [
            (
                StartFailure::NotInstalled,
                VoiceError::Unavailable,
                "not installed",
            ),
            (
                StartFailure::SpawnFailed { os_code: Some(193) },
                VoiceError::ProcessFailed,
                "OS error 193",
            ),
            (
                StartFailure::ExitedEarly {
                    code: Some(-1073741515),
                    stderr: String::new(),
                },
                VoiceError::ProcessFailed,
                "0xc0000135",
            ),
            (
                StartFailure::ExitedEarly {
                    code: Some(1),
                    stderr: "bad model".to_owned(),
                },
                VoiceError::ProcessFailed,
                "Helper said: bad model",
            ),
            (
                StartFailure::StartupTimeout {
                    stderr: String::new(),
                },
                VoiceError::Timeout,
                "did not finish loading",
            ),
            (
                StartFailure::WarmupFailed(VoiceError::Timeout),
                VoiceError::Timeout,
                "first phrase took too long",
            ),
        ];
        for (failure, error, fragment) in cases {
            assert!(failure.to_string().contains(fragment), "{failure}");
            assert_eq!(failure.into_error(), error);
        }
    }

    #[test]
    fn every_failure_keeps_a_distinct_code_and_the_same_learner_message() {
        let cases = [
            (VoiceError::InvalidRequest, IpcErrorCode::InvalidRequest),
            (VoiceError::Unavailable, IpcErrorCode::Unavailable),
            (VoiceError::Busy, IpcErrorCode::Busy),
            (VoiceError::Timeout, IpcErrorCode::Timeout),
            (VoiceError::ProcessFailed, IpcErrorCode::ProcessFailed),
        ];
        for (error, code) in cases {
            let ipc = IpcError::from(error);
            assert_eq!(ipc.code, code);
            assert_eq!(
                ipc.message,
                "Local voice could not play. Use the system voice or try again."
            );
        }
    }
}
