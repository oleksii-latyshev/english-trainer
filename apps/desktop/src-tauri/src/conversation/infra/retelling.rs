use crate::conversation::SessionStore;
use crate::persistence::retelling::SavedRound;
use crate::retelling::domain::AnsweredQuestion;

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

    pub(crate) fn answered_questions_since(
        &self,
        since_ms: i64,
    ) -> rusqlite::Result<Vec<AnsweredQuestion>> {
        self.lock().database.answered_questions_since(since_ms)
    }

    pub(crate) fn retold_prompts_since(&self, since_ms: i64) -> rusqlite::Result<Vec<String>> {
        self.lock().database.retold_prompts_since(since_ms)
    }
}
