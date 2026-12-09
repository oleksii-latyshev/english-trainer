use super::{
    domain::{Lesson, LessonPace},
    error::LessonError,
};

pub trait LessonStore: Send + Sync {
    fn today(&self) -> Result<String, LessonError>;
    fn load(&self, day: &str) -> Result<Option<Lesson>, LessonError>;
    fn save(&self, lesson: &Lesson) -> Result<(), LessonError>;
}

pub trait LessonSources: Send + Sync {
    fn has_due_review(&self) -> Result<bool, LessonError>;
    fn pace(&self) -> Result<PaceReading, LessonError>;
    fn conversation_prompt(&self, session_id: u64) -> Result<Option<String>, LessonError>;
    fn fallback_prompt(&self) -> String;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaceReading {
    pub pace: Option<LessonPace>,
    pub is_below_target: bool,
}
