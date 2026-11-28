use super::{now_ms, to_sql_id, SessionDatabase};
use crate::conversation::StoredTurn;
use rusqlite::{params, OptionalExtension};

pub(crate) const RETELLING_MODE: &str = "retelling";
const RETELLING_LABEL: &str = "Retell 4/3/2";
const REVIEWED_ROUND: i64 = 3;

pub(crate) struct SavedRound {
    pub(crate) transcript: String,
    pub(crate) duration_ms: u64,
    pub(crate) long_pauses: u32,
}

impl SessionDatabase {
    /// Saves a finished retelling as an ended session of its own kind, with no turns, and its
    /// rounds beside it. The session carries the speaking time so Progress counts it.
    pub(crate) fn save_retelling(
        &mut self,
        prompt: &str,
        rounds: &[SavedRound],
    ) -> rusqlite::Result<u64> {
        let total_ms: u64 = rounds.iter().map(|round| round.duration_ms).sum();
        let ended_at = now_ms();
        let started_at = ended_at.saturating_sub(i64::try_from(total_ms).unwrap_or(0));
        let transaction = self.connection.transaction()?;
        transaction.execute(
            "INSERT INTO sessions (mode, scenario, started_at, ended_at, opening_question, topic_id, topic_label, active_duration_ms, practice_mode, practice_phase, written_turn_count, is_mistake_practice)
             VALUES (?1, 'free_conversation', ?2, ?3, ?4, ?1, ?5, ?6, ?1, 'speaking', 0, 0)",
            params![
                RETELLING_MODE,
                started_at,
                ended_at,
                prompt,
                RETELLING_LABEL,
                to_sql_id(total_ms)?
            ],
        )?;
        let session_id = transaction.last_insert_rowid();
        for (index, round) in rounds.iter().enumerate() {
            transaction.execute(
                "INSERT INTO retell_rounds (session_id, round, transcript, duration_ms, long_pauses)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    session_id,
                    i64::try_from(index + 1).unwrap_or(i64::MAX),
                    round.transcript,
                    to_sql_id(round.duration_ms)?,
                    i64::from(round.long_pauses)
                ],
            )?;
        }
        transaction.commit()?;
        u64::try_from(session_id)
            .map_err(|_| rusqlite::Error::IntegralValueOutOfRange(0, session_id))
    }

    /// Makes the last round the one answer of its session so background coaching can read it.
    /// Returns false when the session has no such round. Calling it again changes nothing.
    pub(crate) fn add_reviewed_round(&mut self, session_id: u64) -> rusqlite::Result<bool> {
        let sql_id = to_sql_id(session_id)?;
        let round: Option<(String, i64)> = self
            .connection
            .query_row(
                "SELECT transcript, duration_ms FROM retell_rounds WHERE session_id = ?1 AND round = ?2",
                params![sql_id, REVIEWED_ROUND],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let Some((transcript, duration_ms)) = round else {
            return Ok(false);
        };
        let already_added: i64 = self.connection.query_row(
            "SELECT COUNT(*) FROM turns WHERE session_id = ?1",
            params![sql_id],
            |row| row.get(0),
        )?;
        if already_added == 0 {
            let turn = StoredTurn {
                learner: transcript,
                assistant_reply: String::new(),
                assistant_question: String::new(),
                answered_by: None,
            };
            self.save_turn_with_steering(
                session_id,
                1,
                &turn,
                "voice",
                (None, u64::try_from(duration_ms).ok()),
                None,
            )?;
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rounds() -> Vec<SavedRound> {
        [240_000, 180_000, 120_000]
            .into_iter()
            .map(|duration_ms| SavedRound {
                transcript: "I chased a bug in the parser".into(),
                duration_ms,
                long_pauses: 2,
            })
            .collect()
    }

    #[test]
    fn a_retelling_is_an_ended_session_with_the_speaking_time_and_no_turns() {
        let mut db = SessionDatabase::open_in_memory().unwrap();
        let id = db.save_retelling("Tell me about a bug", &rounds()).unwrap();
        assert_eq!(db.turn_count(id).unwrap(), 0);
        assert!(db.active_session().unwrap().is_none());
        let days = db.active_ms_by_day(0).unwrap();
        assert_eq!(days.iter().map(|day| day.1).sum::<u64>(), 540_000);
    }

    #[test]
    fn reviewing_adds_only_round_three_once() {
        let mut db = SessionDatabase::open_in_memory().unwrap();
        let id = db.save_retelling("Tell me about a bug", &rounds()).unwrap();
        assert!(db.add_reviewed_round(id).unwrap());
        assert!(db.add_reviewed_round(id).unwrap());
        assert_eq!(db.turn_count(id).unwrap(), 1);
    }

    #[test]
    fn an_unknown_session_has_nothing_to_review() {
        let mut db = SessionDatabase::open_in_memory().unwrap();
        assert!(!db.add_reviewed_round(99).unwrap());
    }

    #[test]
    fn a_retelling_is_left_out_of_the_habit_texts() {
        let mut db = SessionDatabase::open_in_memory().unwrap();
        let id = db.save_retelling("Tell me about a bug", &rounds()).unwrap();
        db.add_reviewed_round(id).unwrap();
        assert!(db.finished_session_texts(id).unwrap().is_empty());
    }
}
