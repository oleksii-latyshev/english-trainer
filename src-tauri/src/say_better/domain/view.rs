use crate::providers::AttemptComparison;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SayBetterOverview {
    pub due_count: u32,
}

/// What a card shows before the learner speaks: the better version is not sent yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SayBetterCard {
    pub session_id: u64,
    pub sequence: u32,
    pub question: String,
    pub said: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SayBetterRun {
    pub cards: Vec<SayBetterCard>,
}

/// The reveal after the learner spoke: the better version and which phrases were said.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SayBetterResult {
    pub passed: bool,
    pub left_queue: bool,
    pub comes_back_in_days: Option<u32>,
    pub comparison: AttemptComparison,
}
