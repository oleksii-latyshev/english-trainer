use crate::check_in::say_it::error::SayItError;
use crate::check_in::say_it::ports::{LearnerContext, PhraseReviewer};
use crate::conversation::SessionStore;
use crate::learning::{LearningService, ReviewResponse};
use crate::personal_profile::PersonalProfile;

pub struct SessionLearner {
    sessions: SessionStore,
}

impl SessionLearner {
    pub fn new(sessions: SessionStore) -> Self {
        Self { sessions }
    }
}

impl LearnerContext for SessionLearner {
    fn today(&self) -> Result<String, SayItError> {
        self.sessions
            .with_connection(|connection| {
                connection.query_row("SELECT date('now', 'localtime')", [], |row| row.get(0))
            })
            .map_err(SayItError::storage("read the date for"))
    }

    fn native_language(&self) -> Result<String, SayItError> {
        self.sessions
            .translation_settings()
            .map(|settings| settings.native_language)
            .map_err(SayItError::storage("read the language for"))
    }

    fn profile(&self) -> PersonalProfile {
        self.sessions
            .stored_personal_profile()
            .map(|profile| profile.without_name())
            .unwrap_or_default()
    }
}

pub struct LearningReviewer {
    learning: LearningService,
}

impl LearningReviewer {
    pub fn new(learning: LearningService) -> Self {
        Self { learning }
    }
}

impl PhraseReviewer for LearningReviewer {
    fn review(&self, card_id: u64, response: ReviewResponse) -> Result<(), SayItError> {
        self.learning
            .review_phrase(card_id, response)
            .map_err(SayItError::Memory)
    }
}
