use crate::conversation::SessionStore;
use crate::persistence::retelling::SavedRound;
use crate::retelling::{domain::RetellRoundInput, error::RetellingError, ports::RetellStore};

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
}
