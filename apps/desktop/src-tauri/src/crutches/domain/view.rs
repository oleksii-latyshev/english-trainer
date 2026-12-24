use crate::learning::calque::CalqueSource;
use serde::{Deserialize, Serialize};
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ConnectorCard {
    pub word: String,
    pub why: String,
    pub example: String,
    pub in_session: u32,
    pub aim: u32,
    pub trend: Vec<u32>,
    pub streak: u32,
    pub needed: u32,
    pub is_done: bool,
    pub since: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ShapePartKind {
    Point,
    Reason,
    Example,
    WrapUp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ShapeStatus {
    Present,
    Weak,
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ShapeRating {
    pub part: ShapePartKind,
    pub status: ShapeStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ShapeLine {
    pub part: ShapePartKind,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AnswerShape {
    pub sequence: u32,
    pub question: String,
    pub answer: String,
    pub ratings: Vec<ShapeRating>,
    pub summary: String,
    pub reshaped: Vec<ShapeLine>,
}
