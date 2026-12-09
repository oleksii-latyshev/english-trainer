use crate::learning::calque::CalqueSource;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CrutchExample {
    pub before: String,
    pub said_phrase: String,
    pub replacement: String,
    pub after: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CrutchCard {
    pub phrase: String,
    pub why: String,
    pub calque: Option<CalqueSource>,
    pub replacements: Vec<String>,
    pub in_session: u32,
    pub trend: Vec<u32>,
    pub example: Option<CrutchExample>,
    pub calm_conversations: u32,
    pub calm_needed: u32,
    pub is_done: bool,
    pub since: String,
}
