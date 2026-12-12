use crate::conversation::SessionStore;
use crate::model_answer::{
    domain::{StoredAnswer, StoredStatus},
    error::ModelAnswerError,
    ports::ModelAnswerStore,
};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct SessionAnswerStore {
    sessions: SessionStore,
}

impl SessionAnswerStore {
    pub fn new(sessions: SessionStore) -> Self {
        Self { sessions }
    }
}

fn storage(operation: &'static str) -> impl FnOnce(rusqlite::Error) -> ModelAnswerError {
    move |source| ModelAnswerError::Storage {
        operation,
        source: Box::new(source),
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}

fn json_column<T: serde::de::DeserializeOwned>(
    row: &rusqlite::Row<'_>,
    index: usize,
) -> rusqlite::Result<T> {
    serde_json::from_str(&row.get::<_, String>(index)?).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(
            index,
            rusqlite::types::Type::Text,
            Box::new(error),
        )
    })
}

fn load(connection: &Connection, day: &str) -> rusqlite::Result<Option<StoredAnswer>> {
    connection
        .query_row(
            "SELECT day, status, question, sentences_json, failure, shadowed_json, caught_json
             FROM model_answers WHERE day = ?1",
            [day],
            |row| {
                let shadowed: Vec<u32> = json_column(row, 5)?;
                let caught: Vec<u32> = json_column(row, 6)?;
                Ok(StoredAnswer {
                    day: row.get(0)?,
                    status: StoredStatus::parse(&row.get::<_, String>(1)?)
                        .ok_or(rusqlite::Error::InvalidQuery)?,
                    question: row.get(2)?,
                    sentences: json_column(row, 3)?,
                    failure: row.get(4)?,
                    shadowed: shadowed.into_iter().collect::<BTreeSet<u32>>(),
                    caught: caught.into_iter().collect::<BTreeSet<u32>>(),
                })
            },
        )
        .optional()
}

fn save(connection: &Connection, answer: &StoredAnswer) -> rusqlite::Result<()> {
    let sentences = serde_json::to_string(&answer.sentences)
        .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
    let shadowed = serde_json::to_string(&answer.shadowed)
        .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
    let caught = serde_json::to_string(&answer.caught)
        .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
    let now = now_ms();
    connection.execute(
        "INSERT INTO model_answers (day, status, question, sentences_json, failure, shadowed_json, caught_json, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)
         ON CONFLICT(day) DO UPDATE SET
            status = excluded.status, question = excluded.question,
            sentences_json = excluded.sentences_json, failure = excluded.failure,
            shadowed_json = excluded.shadowed_json, caught_json = excluded.caught_json,
            updated_at = excluded.updated_at",
        params![
            answer.day,
            answer.status.as_str(),
            answer.question,
            sentences,
            answer.failure,
            shadowed,
            caught,
            now,
        ],
    )?;
    Ok(())
}

impl ModelAnswerStore for SessionAnswerStore {
    fn today(&self) -> Result<String, ModelAnswerError> {
        self.sessions
            .with_connection(|connection| {
                connection.query_row("SELECT date('now', 'localtime')", [], |row| row.get(0))
            })
            .map_err(storage("read"))
    }

    fn load(&self, day: &str) -> Result<Option<StoredAnswer>, ModelAnswerError> {
        self.sessions
            .with_connection(|connection| load(connection, day))
            .map_err(storage("read"))
    }

    fn save(&self, answer: &StoredAnswer) -> Result<(), ModelAnswerError> {
        self.sessions
            .with_connection(|connection| save(connection, answer))
            .map_err(storage("save"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::SessionDatabase;

    fn answer() -> StoredAnswer {
        let mut answer = StoredAnswer::preparing("2026-12-11".into(), "How was it?".into())
            .ready(vec!["One.".into(), "Two.".into(), "Three.".into()]);
        answer.shadowed.insert(1);
        answer.caught.insert(0);
        answer
    }

    #[test]
    fn a_saved_answer_is_read_back_with_its_sentences_and_shadowed_takes() {
        let db = SessionDatabase::open_in_memory().unwrap();
        save(db.connection(), &answer()).unwrap();
        assert_eq!(load(db.connection(), "2026-12-11").unwrap(), Some(answer()));
    }

    #[test]
    fn saving_again_updates_the_same_day_and_keeps_the_failure() {
        let db = SessionDatabase::open_in_memory().unwrap();
        let preparing = StoredAnswer::preparing("2026-12-11".into(), "How was it?".into());
        save(db.connection(), &preparing).unwrap();
        let failed = preparing.failed(crate::model_answer::domain::WriteFailure::Quota);
        save(db.connection(), &failed).unwrap();
        let rows: i64 = db
            .connection()
            .query_row("SELECT COUNT(*) FROM model_answers", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 1);
        assert_eq!(load(db.connection(), "2026-12-11").unwrap(), Some(failed));
    }

    #[test]
    fn another_day_has_no_answer() {
        let db = SessionDatabase::open_in_memory().unwrap();
        save(db.connection(), &answer()).unwrap();
        assert_eq!(load(db.connection(), "2026-12-12").unwrap(), None);
    }
}
