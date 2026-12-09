use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WorkKind {
    SlackReply,
    PrReview,
    IncidentUpdate,
    ClientEmail,
    Standup,
}

impl WorkKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::SlackReply => "a Slack reply in a work thread",
            Self::PrReview => "a pull request review comment",
            Self::IncidentUpdate => "an incident update for the team and stakeholders",
            Self::ClientEmail => "an email to a client",
            Self::Standup => "a written standup update",
        }
    }

    pub fn tone_goal(self) -> &'static str {
        match self {
            Self::SlackReply => "short, friendly and direct, with a clear answer first",
            Self::PrReview => "kind and specific, asks for the change without sounding harsh",
            Self::IncidentUpdate => {
                "calm and factual: what broke, who is affected, what happens next"
            }
            Self::ClientEmail => "polite, clear and professional, with one clear ask or answer",
            Self::Standup => "brief and concrete: yesterday, today, blockers",
        }
    }
}
