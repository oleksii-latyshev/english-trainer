use crate::conversation::StoredTurn;
#[cfg(test)]
use crate::learning::{LearningStatus, MistakeRecord};
#[cfg(test)]
use crate::providers::FocusCategory;
use crate::providers::{AnswerProvider, AnsweredBy, AttemptComparison, TurnFeedback};
use rusqlite::{params, Connection, OptionalExtension};

mod ai_settings;
mod api_usage;
mod coaching;
pub(crate) mod finished_sessions;
mod focus_rule;
mod habits;
pub(crate) use coaching::{CoachingProgress, UncoachedAnswer};
mod learning_library;
mod learning_targets;
#[cfg(test)]
pub(crate) use learning_targets::SteeringKind;
pub(crate) use learning_targets::TargetKey;
mod mistake_practice;
pub(crate) mod retelling;
mod schema;
pub(crate) mod session_metadata;
pub(crate) mod session_wrapup;
mod speaking_activity;
mod speech_settings;
mod translation_cache;
mod translation_settings;
mod usage_wins;
use std::path::Path;

pub(crate) const SCHEMA_VERSION: i64 = 31;

fn stored_turn(row: &rusqlite::Row<'_>) -> rusqlite::Result<StoredTurn> {
    let provider: Option<String> = row.get(3)?;
    let model: Option<String> = row.get(4)?;
    let is_backup: Option<bool> = row.get(5)?;
    let answered_by = match (provider.as_deref().and_then(AnswerProvider::parse), model) {
        (Some(provider), Some(model)) => Some(AnsweredBy {
            provider,
            model,
            is_backup: is_backup.unwrap_or(false),
        }),
        _ => None,
    };
    Ok(StoredTurn {
        learner: row.get(0)?,
        assistant_reply: row.get(1)?,
        assistant_question: row.get(2)?,
        answered_by,
    })
}

/// Per-turn details kept beside a turn; each is absent for turns stored before it was recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TurnDetails {
    /// Time to Eva's first words, or the whole provider latency when there was no first-token time.
    pub reply_ms: Option<u64>,
    /// How long the learner spoke the answer; absent for typed answers.
    pub answer_duration_ms: Option<u64>,
    /// The learner opened a help level for this answer before sending it.
    pub help_used: bool,
}

pub struct SessionDatabase {
    connection: Connection,
}

impl SessionDatabase {
    #[cfg(test)]
    pub fn open_in_memory() -> rusqlite::Result<Self> {
        let connection = Connection::open_in_memory()?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        migrate(&connection)?;
        Ok(Self { connection })
    }

    pub fn open(path: impl AsRef<Path>) -> rusqlite::Result<Self> {
        let connection = Connection::open(path)?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        connection.busy_timeout(std::time::Duration::from_secs(5))?;
        migrate(&connection)?;
        Ok(Self { connection })
    }

    pub fn turns(&self, session_id: u64) -> rusqlite::Result<Vec<StoredTurn>> {
        let mut statement = self.connection.prepare(
            "SELECT user_transcript, assistant_reply, assistant_question, answered_by_provider, answered_by_model, answered_by_backup FROM turns WHERE session_id = ?1 ORDER BY sequence",
        )?;
        let rows = statement.query_map(
            [i64::try_from(session_id)
                .map_err(|_| rusqlite::Error::IntegralValueOutOfRange(0, i64::MAX))?],
            stored_turn,
        )?;
        rows.collect()
    }

    #[cfg(test)]
    pub fn save_turn(
        &mut self,
        session_id: u64,
        sequence: usize,
        turn: &StoredTurn,
    ) -> rusqlite::Result<()> {
        self.save_turn_with_source(session_id, sequence, turn, "voice")
    }

    #[cfg(test)]
    pub fn save_turn_with_source(
        &mut self,
        session_id: u64,
        sequence: usize,
        turn: &StoredTurn,
        input_source: &str,
    ) -> rusqlite::Result<()> {
        self.save_turn_with_details(session_id, sequence, turn, input_source, None, None)
    }

    #[cfg(test)]
    pub fn save_turn_with_details(
        &mut self,
        session_id: u64,
        sequence: usize,
        turn: &StoredTurn,
        input_source: &str,
        reply_ms: Option<u64>,
        answer_duration_ms: Option<u64>,
    ) -> rusqlite::Result<()> {
        self.save_turn_with_steering(
            session_id,
            sequence,
            turn,
            input_source,
            (reply_ms, answer_duration_ms),
            None,
        )
    }

    /// Saves a turn and, when Eva's question steered toward a saved item, which item, in one
    /// transaction. The answer to that question is the next sequence.
    pub fn save_turn_with_steering(
        &mut self,
        session_id: u64,
        sequence: usize,
        turn: &StoredTurn,
        input_source: &str,
        (reply_ms, answer_duration_ms): (Option<u64>, Option<u64>),
        steered: Option<TargetKey>,
    ) -> rusqlite::Result<()> {
        let transaction = self.connection.transaction()?;
        transaction.execute(
            "INSERT INTO turns (session_id, sequence, user_transcript, assistant_reply, assistant_question, created_at, answered_by_provider, answered_by_model, answered_by_backup, reply_ms, answer_duration_ms) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![i64::try_from(session_id).map_err(|_| rusqlite::Error::IntegralValueOutOfRange(0, i64::MAX))?, i64::try_from(sequence).unwrap_or(i64::MAX), turn.learner, turn.assistant_reply, turn.assistant_question, now_ms(), turn.answered_by.as_ref().map(|by| by.provider.as_str()), turn.answered_by.as_ref().map(|by| by.model.as_str()), turn.answered_by.as_ref().map(|by| by.is_backup), reply_ms.map(to_sql_id).transpose()?, answer_duration_ms.map(to_sql_id).transpose()?],
        )?;
        transaction.execute(
            "INSERT INTO turn_input_sources (session_id, sequence, input_source) VALUES (?1, ?2, ?3)",
            params![to_sql_id(session_id)?, to_sql_sequence(sequence)?, input_source],
        )?;
        if let Some((item_type, item_id)) = steered {
            transaction.execute(
                "INSERT INTO turn_steering (session_id, sequence, item_type, item_id) VALUES (?1, ?2, ?3, ?4)",
                params![
                    to_sql_id(session_id)?,
                    to_sql_sequence(sequence)?,
                    item_type.as_str(),
                    to_sql_id(item_id)?
                ],
            )?;
        }
        transaction.commit()
    }

    pub fn delete_turn(&mut self, session_id: u64, sequence: usize) -> rusqlite::Result<()> {
        self.connection.execute(
            "DELETE FROM turns WHERE session_id = ?1 AND sequence = ?2",
            params![to_sql_id(session_id)?, to_sql_sequence(sequence)?],
        )?;
        Ok(())
    }

    pub fn turn_input_sources(&self, session_id: u64) -> rusqlite::Result<Vec<String>> {
        let mut statement = self.connection.prepare(
            "SELECT COALESCE(s.input_source, 'voice') FROM turns t LEFT JOIN turn_input_sources s ON s.session_id = t.session_id AND s.sequence = t.sequence WHERE t.session_id = ?1 ORDER BY t.sequence",
        )?;
        let rows = statement.query_map([to_sql_id(session_id)?], |row| row.get(0))?;
        rows.collect()
    }

    /// Reply time, answer duration and help use for each turn, in turn order.
    pub fn turn_details(&self, session_id: u64) -> rusqlite::Result<Vec<TurnDetails>> {
        let mut statement = self.connection.prepare(
            "SELECT t.reply_ms, t.answer_duration_ms, h.sequence IS NOT NULL FROM turns t LEFT JOIN answer_help_uses h ON h.session_id = t.session_id AND h.sequence = t.sequence WHERE t.session_id = ?1 ORDER BY t.sequence",
        )?;
        let rows = statement.query_map([to_sql_id(session_id)?], |row| {
            let reply_ms: Option<i64> = row.get(0)?;
            let answer_duration_ms: Option<i64> = row.get(1)?;
            Ok(TurnDetails {
                reply_ms: reply_ms.and_then(|value| u64::try_from(value).ok()),
                answer_duration_ms: answer_duration_ms.and_then(|value| u64::try_from(value).ok()),
                help_used: row.get(2)?,
            })
        })?;
        rows.collect()
    }

    /// Per-answer exposure excludes that answer from independent spoken evidence.
    pub fn has_answer_help_used(&self, session_id: u64, sequence: usize) -> rusqlite::Result<bool> {
        self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM answer_help_uses WHERE session_id = ?1 AND sequence = ?2)",
            rusqlite::params![to_sql_id(session_id)?, to_sql_sequence(sequence)?],
            |row| row.get(0),
        )
    }

    /// Records help once for the pending answer.
    pub fn record_answer_help_used(
        &mut self,
        session_id: u64,
        sequence: usize,
    ) -> rusqlite::Result<()> {
        self.connection.execute(
            "INSERT OR IGNORE INTO answer_help_uses (session_id, sequence) VALUES (?1, ?2)",
            params![to_sql_id(session_id)?, to_sql_sequence(sequence)?],
        )?;
        Ok(())
    }

    pub fn is_voice_turn(&self, session_id: u64, sequence: usize) -> rusqlite::Result<bool> {
        self.connection.query_row(
            "SELECT COALESCE(s.input_source, 'voice') = 'voice' FROM turns t LEFT JOIN turn_input_sources s ON s.session_id = t.session_id AND s.sequence = t.sequence WHERE t.session_id = ?1 AND t.sequence = ?2",
            params![to_sql_id(session_id)?, to_sql_sequence(sequence)?],
            |row| row.get(0),
        ).optional().map(|value| value.unwrap_or(false))
    }

    #[cfg(test)]
    pub fn update_turn(
        &mut self,
        session_id: u64,
        sequence: usize,
        assistant_reply: &str,
        assistant_question: &str,
        answered_by: Option<&AnsweredBy>,
        reply_ms: Option<u64>,
    ) -> rusqlite::Result<bool> {
        let count = self.connection.execute(
            "UPDATE turns SET assistant_reply = ?1, assistant_question = ?2, answered_by_provider = ?5, answered_by_model = ?6, answered_by_backup = ?7, reply_ms = ?8 WHERE session_id = ?3 AND sequence = ?4",
            params![
                assistant_reply,
                assistant_question,
                to_sql_id(session_id)?,
                to_sql_sequence(sequence)?,
                answered_by.map(|by| by.provider.as_str()),
                answered_by.map(|by| by.model.as_str()),
                answered_by.map(|by| by.is_backup),
                reply_ms.map(to_sql_id).transpose()?,
            ],
        )?;
        Ok(count == 1)
    }

    pub fn turn(&self, session_id: u64, sequence: usize) -> rusqlite::Result<Option<StoredTurn>> {
        self.connection
            .query_row(
                "SELECT user_transcript, assistant_reply, assistant_question, answered_by_provider, answered_by_model, answered_by_backup FROM turns WHERE session_id = ?1 AND sequence = ?2",
                params![to_sql_id(session_id)?, to_sql_sequence(sequence)?],
                stored_turn,
            )
            .optional()
    }

    pub fn turn_feedback(
        &self,
        session_id: u64,
        sequence: usize,
    ) -> rusqlite::Result<Option<TurnFeedback>> {
        let encoded: Option<String> = self
            .connection
            .query_row(
                "SELECT feedback_json FROM turn_feedback WHERE session_id = ?1 AND sequence = ?2",
                params![to_sql_id(session_id)?, to_sql_sequence(sequence)?],
                |row| row.get(0),
            )
            .optional()?;
        encoded
            .map(|json| {
                serde_json::from_str(&json).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })
            })
            .transpose()
    }

    pub fn save_comparison(
        &mut self,
        session_id: u64,
        comparison: &AttemptComparison,
    ) -> rusqlite::Result<()> {
        let encoded = serde_json::to_string(comparison)
            .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
        self.connection.execute(
            "INSERT INTO attempt_comparisons (session_id, sequence, comparison_json, created_at) VALUES (?1, ?2, ?3, ?4) ON CONFLICT(session_id, sequence) DO UPDATE SET comparison_json = excluded.comparison_json, created_at = excluded.created_at",
            params![to_sql_id(session_id)?, to_sql_sequence(comparison.turn_sequence)?, encoded, now_ms()],
        )?;
        Ok(())
    }

    pub fn comparisons(&self, session_id: u64) -> rusqlite::Result<Vec<AttemptComparison>> {
        let mut statement = self.connection.prepare(
            "SELECT comparison_json FROM attempt_comparisons WHERE session_id = ?1 ORDER BY sequence",
        )?;
        let rows = statement.query_map([to_sql_id(session_id)?], |row| {
            let json: String = row.get(0)?;
            serde_json::from_str(&json).map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    0,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })
        })?;
        rows.collect()
    }

    pub fn finish_session(&mut self, session_id: u64) -> rusqlite::Result<bool> {
        Ok(self.connection.execute(
            "UPDATE sessions SET ended_at = ?1 WHERE id = ?2 AND ended_at IS NULL",
            params![
                now_ms(),
                i64::try_from(session_id)
                    .map_err(|_| rusqlite::Error::IntegralValueOutOfRange(0, i64::MAX))?
            ],
        )? == 1)
    }

    #[cfg(test)]
    pub fn turn_count(&self, session_id: u64) -> rusqlite::Result<usize> {
        self.connection.query_row(
            "SELECT COUNT(*) FROM turns WHERE session_id = ?1",
            [i64::try_from(session_id)
                .map_err(|_| rusqlite::Error::IntegralValueOutOfRange(0, i64::MAX))?],
            |row| row.get::<_, i64>(0).map(|count| count as usize),
        )
    }

    #[cfg(test)]
    pub fn mistake_by_key(&self, key: &str) -> rusqlite::Result<Option<MistakeRecord>> {
        self.connection
            .query_row(
                "SELECT id, normalized_key, category, original_example, corrected_example,
                        explanation, times_seen, times_correct_afterwards, last_seen_at,
                        last_reviewed_at, next_review_at, interval_days, ease_factor, status
                 FROM mistakes WHERE normalized_key = ?1",
                params![key],
                |row| {
                    let cat_str: String = row.get(2)?;
                    let category = match cat_str.as_str() {
                        "vocabulary" => FocusCategory::Vocabulary,
                        "coherence" => FocusCategory::Coherence,
                        "interaction" => FocusCategory::Interaction,
                        _ => FocusCategory::Grammar,
                    };
                    let status_str: String = row.get(13)?;
                    let next_review: i64 = row.get(10)?;
                    Ok(MistakeRecord {
                        id: row.get::<_, i64>(0)? as u64,
                        normalized_key: row.get(1)?,
                        category,
                        original_example: row.get(3)?,
                        corrected_example: row.get(4)?,
                        explanation: row.get(5)?,
                        times_seen: row.get::<_, i64>(6)? as usize,
                        times_correct_afterwards: row.get::<_, i64>(7)? as usize,
                        last_seen_at: row.get(8)?,
                        last_reviewed_at: row.get(9)?,
                        next_review_at: next_review,
                        interval_days: row.get(11)?,
                        ease_factor: row.get(12)?,
                        status: LearningStatus::parse(&status_str).unwrap_or(LearningStatus::New),
                        is_due: next_review <= now_ms(),
                    })
                },
            )
            .optional()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredSession {
    pub id: u64,
    pub topic_id: String,
    pub topic_label: String,
    pub topic_custom: Option<String>,
    pub duration_goal_seconds: Option<u32>,
    pub active_duration_ms: u64,
    pub started_at: i64,
    pub opening_question: String,
    pub practice_mode: String,
    pub practice_phase: String,
    pub written_turn_count: usize,
    pub is_mistake_practice: bool,
    pub interview_plan: Option<String>,
}

use schema::migrate;

fn to_sql_id(value: u64) -> rusqlite::Result<i64> {
    i64::try_from(value).map_err(|_| rusqlite::Error::IntegralValueOutOfRange(0, i64::MAX))
}

fn to_u64_id(value: i64) -> rusqlite::Result<u64> {
    u64::try_from(value).map_err(|_| rusqlite::Error::IntegralValueOutOfRange(0, -1))
}

fn to_safe_u64_id(value: i64) -> rusqlite::Result<u64> {
    let id = to_u64_id(value)?;
    if id == 0 || id > 9_007_199_254_740_991 {
        return Err(rusqlite::Error::IntegralValueOutOfRange(0, value));
    }
    Ok(id)
}

fn to_sql_sequence(value: usize) -> rusqlite::Result<i64> {
    i64::try_from(value).map_err(|_| rusqlite::Error::IntegralValueOutOfRange(0, i64::MAX))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
