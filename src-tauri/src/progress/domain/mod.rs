mod rules;
mod weekly;

use serde::Serialize;
use ts_rs::TS;

pub use weekly::summarise;

/// Weeks shown, the current one included.
pub const WEEKS: usize = 8;

/// A mistake rule has to show up in this many of the weeks to count as one that keeps coming back.
pub const MIN_RECURRING_WEEKS: usize = 3;
/// A rule needs this many mistakes in the earlier weeks before an improvement says anything.
pub const MIN_EARLIER_MISTAKES: usize = 2;
/// Habit words and own-speech examples listed.
pub const LATEST_OWN_USES: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressSession {
    pub id: u64,
    pub weeks_ago: usize,
    pub started_on: String,
    pub active_ms: u64,
    pub is_text_chat: bool,
    pub answers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MistakeEvent {
    pub session_id: u64,
    pub sequence: u32,
    pub rule_key: String,
    pub said: String,
    pub more_natural: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnUse {
    pub session_id: u64,
    pub phrase: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorrectUseSource {
    SteeredAnswer,
    PracticeAttempt,
}

/// A learner's own words in which a rule was used correctly, oldest first within its source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrectUse {
    pub rule_key: String,
    pub source: CorrectUseSource,
    pub date: String,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgressData {
    pub week_starts: Vec<String>,
    pub sessions: Vec<ProgressSession>,
    pub mistakes: Vec<MistakeEvent>,
    pub own_uses: Vec<OwnUse>,
    pub correct_uses: Vec<CorrectUse>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct RuleExample {
    pub said: String,
    pub more_natural: String,
    pub date: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct RuleAfter {
    pub said: String,
    pub date: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct RuleChange {
    pub title: String,
    pub earlier_per_100_words: f64,
    pub recent_per_100_words: f64,
    pub weeks_seen: u32,
    pub example: RuleExample,
    pub after: Option<RuleAfter>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MistakeTrend {
    pub per_100_words: Vec<Option<f64>>,
    pub improved: Option<RuleChange>,
    pub recurring: Option<RuleChange>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct OwnSpeechExample {
    pub phrase: String,
    pub date: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct OwnSpeechTrend {
    pub per_week: Vec<Option<u32>>,
    pub latest: Vec<OwnSpeechExample>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct HabitTrend {
    pub word: String,
    pub per_100_words: Vec<Option<f64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct SpeakingTrend {
    pub minutes: Vec<Option<u32>>,
    pub average_answer_words: Vec<Option<f64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Progress {
    pub week_starts: Vec<String>,
    pub mistakes: MistakeTrend,
    pub own_speech: OwnSpeechTrend,
    pub habits: Vec<HabitTrend>,
    pub speaking: SpeakingTrend,
}
