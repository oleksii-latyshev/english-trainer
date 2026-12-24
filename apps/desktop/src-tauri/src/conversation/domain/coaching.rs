use crate::providers::{ProviderErrorCode, TurnFeedback};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CoachingFailure {
    SignedOut,
    Unavailable,
    Timeout,
    Other,
}

impl CoachingFailure {
    pub fn from_code(code: ProviderErrorCode) -> Self {
        match code {
            ProviderErrorCode::Unauthorized => Self::SignedOut,
            ProviderErrorCode::Unavailable => Self::Unavailable,
            ProviderErrorCode::Timeout => Self::Timeout,
            _ => Self::Other,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::SignedOut => "signed_out",
            Self::Unavailable => "unavailable",
            Self::Timeout => "timeout",
            Self::Other => "other",
        }
    }

    pub fn parse(value: Option<&str>) -> Self {
        match value {
            Some("signed_out") => Self::SignedOut,
            Some("unavailable") => Self::Unavailable,
            Some("timeout") => Self::Timeout,
            _ => Self::Other,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(tag = "state", rename_all = "snake_case")]
#[ts(export)]
pub enum TurnCoaching {
    Pending,
    Paused,
    Failed { reason: CoachingFailure },
    Ready { feedback: TurnFeedback },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_provider_failure_keeps_its_reason_through_storage() {
        for (code, reason) in [
            (ProviderErrorCode::Unauthorized, CoachingFailure::SignedOut),
            (ProviderErrorCode::Unavailable, CoachingFailure::Unavailable),
            (ProviderErrorCode::Timeout, CoachingFailure::Timeout),
            (ProviderErrorCode::InvalidOutput, CoachingFailure::Other),
        ] {
            let failure = CoachingFailure::from_code(code);
            assert_eq!(failure, reason);
            assert_eq!(CoachingFailure::parse(Some(failure.as_str())), reason);
        }
        assert_eq!(CoachingFailure::parse(None), CoachingFailure::Other);
    }
}
