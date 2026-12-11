use crate::mistakes::HeardFix;

use super::{
    domain::{Lesson, LessonPace, LessonPhrase, TomorrowFix},
    error::LessonError,
};

pub trait LessonStore: Send + Sync {
    fn today(&self) -> Result<String, LessonError>;
    fn load(&self, day: &str) -> Result<Option<Lesson>, LessonError>;
    fn save(&self, lesson: &Lesson) -> Result<(), LessonError>;
}

pub trait LessonSources: Send + Sync {
    fn has_fix_items(&self) -> Result<bool, LessonError>;
    fn has_phrases(&self) -> Result<bool, LessonError>;
    fn pace(&self) -> Result<PaceReading, LessonError>;
    fn conversation_prompt(&self, session_id: u64) -> Result<Option<String>, LessonError>;
    fn fallback_prompt(&self) -> String;
    fn conversation_pace(&self, session_id: u64) -> Result<Option<u32>, LessonError>;
    fn heard_again(
        &self,
        session_id: u64,
        retell_session_id: u64,
    ) -> Result<Vec<HeardFix>, LessonError>;
    fn phrases(
        &self,
        session_id: u64,
        retell_session_id: Option<u64>,
    ) -> Result<Vec<LessonPhrase>, LessonError>;
    fn came_back(&self, mistake_ids: &[u64]) -> Result<(), LessonError>;
    fn tomorrow(&self) -> Result<Vec<TomorrowFix>, LessonError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaceReading {
    pub pace: Option<LessonPace>,
    pub is_below_target: bool,
}
