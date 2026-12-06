use crate::conversation::SessionStore;
use crate::work_writing::{domain::WorkProfile, ports::WorkStore};

pub struct SessionWorkStore {
    sessions: SessionStore,
}

impl SessionWorkStore {
    pub fn new(sessions: SessionStore) -> Self {
        Self { sessions }
    }
}

impl WorkStore for SessionWorkStore {
    fn profile(&self) -> WorkProfile {
        self.sessions
            .stored_personal_profile()
            .map(|profile| WorkProfile {
                role: profile.role,
                stack: profile.stack,
            })
            .unwrap_or_default()
    }
}
