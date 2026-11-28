use crate::conversation::SessionStore;
use crate::persistence::retelling::SavedRound;

impl SessionStore {
    pub(crate) fn save_retelling(
        &self,
        prompt: &str,
        rounds: &[SavedRound],
    ) -> rusqlite::Result<u64> {
        self.lock().database.save_retelling(prompt, rounds)
    }

    pub(crate) fn add_reviewed_round(&self, session_id: u64) -> rusqlite::Result<bool> {
        self.lock().database.add_reviewed_round(session_id)
    }
}
