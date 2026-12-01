use crate::providers::AttemptComparison;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SayBetterOverview {
    pub due_count: u32,
}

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SayBetterResult {
    pub passed: bool,
    pub left_queue: bool,
    pub comes_back_in_days: Option<u32>,
    pub comparison: AttemptComparison,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RehearsalCard {
    pub session_id: u64,
    pub sequence: u32,
    pub question: String,
    pub said: String,
    pub better: String,
    pub phrases: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RehearsalRun {
    pub cards: Vec<RehearsalCard>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RehearsalResult {
    pub passed: bool,
    pub comes_back_in_days: Option<u32>,
    pub comparison: AttemptComparison,
}
