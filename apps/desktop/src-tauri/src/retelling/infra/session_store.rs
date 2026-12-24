use crate::conversation::SessionStore;
use crate::persistence::retelling::SavedRound;
use crate::retelling::{
    domain::{AnsweredQuestion, RetellProfile, RetellRoundInput},
    error::RetellingError,
    ports::RetellStore,
};

pub struct SessionRetellStore {
    sessions: SessionStore,
}

impl SessionRetellStore {
    pub fn new(sessions: SessionStore) -> Self {
        Self { sessions }
    }
}

fn storage(operation: &'static str) -> impl FnOnce(rusqlite::Error) -> RetellingError {
    move |source| RetellingError::Storage {
        operation,
        source: Box::new(source),
    }
}

impl RetellStore for SessionRetellStore {
    fn save(&self, prompt: &str, rounds: &[RetellRoundInput]) -> Result<u64, RetellingError> {
        let rounds: Vec<SavedRound> = rounds
            .iter()
            .map(|round| SavedRound {
                transcript: round.transcript.clone(),
                duration_ms: round.duration_ms,
                long_pauses: round.long_pauses,
            })
            .collect();
        self.sessions
            .save_retelling(prompt, &rounds)
            .map_err(storage("save"))
    }

    fn add_reviewed_round(&self, session_id: u64) -> Result<bool, RetellingError> {
        self.sessions
            .add_reviewed_round(session_id)
            .map_err(storage("read"))
    }

    fn answered_questions(&self, since_ms: i64) -> Result<Vec<AnsweredQuestion>, RetellingError> {
        self.sessions
            .answered_questions_since(since_ms)
            .map_err(storage("read"))
    }

    fn profile(&self) -> Result<RetellProfile, RetellingError> {
        let profile = self
            .sessions
            .stored_personal_profile()
            .map_err(storage("read"))?;
        Ok(RetellProfile {
            role: profile.role,
            stack: profile.stack,
            interests: profile.interests,
        })
    }

    fn retold_prompts(&self, since_ms: i64) -> Result<Vec<String>, RetellingError> {
        self.sessions
            .retold_prompts_since(since_ms)
            .map_err(storage("read"))
    }
}
