use crate::conversation::error::ConversationError;
use crate::conversation::SessionStore;
use crate::phrase_drill::domain::content::DrillContent;
use crate::phrase_drill::domain::phrase::{coaching_settled, drill_phrases, DrillPhrase};
use crate::phrase_drill::domain::run::{DrillRecord, DrillStatus, DrillStep, StepAttempt};
use crate::phrase_drill::domain::translation::PhraseTranslation;
use crate::phrase_drill::error::PhraseDrillError;
use crate::phrase_drill::ports::{DrillSave, DrillStore, SessionWork};
use rusqlite::{params, Connection};
use std::collections::HashSet;

#[derive(Clone)]
pub struct SessionDrillStore {
    sessions: SessionStore,
}

fn sql_id(id: u64) -> i64 {
    i64::try_from(id).unwrap_or(i64::MAX)
}

fn to_id(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

fn json(content: &DrillContent) -> rusqlite::Result<String> {
    serde_json::to_string(content)
        .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))
}

impl SessionDrillStore {
    pub fn new(sessions: SessionStore) -> Self {
        Self { sessions }
    }

    fn run<T>(
        &self,
        operation: &'static str,
        work: impl FnOnce(&mut Connection) -> rusqlite::Result<T>,
    ) -> Result<T, PhraseDrillError> {
        self.sessions
            .with_connection(work)
            .map_err(PhraseDrillError::storage(operation))
    }

    fn phrases_of(&self, session_id: u64) -> Result<Option<Vec<DrillPhrase>>, PhraseDrillError> {
        let dialogue = match self.sessions.dialogue(session_id) {
            Ok(dialogue) => dialogue,
            Err(ConversationError::InvalidSession) => return Ok(Some(Vec::new())),
            Err(error) => return Err(PhraseDrillError::session("read")(error)),
        };
        Ok(coaching_settled(&dialogue.coaching)
            .then(|| drill_phrases(&dialogue.debrief_words, &dialogue.coaching)))
    }

    fn unprepared_sessions(&self, since_ms: i64) -> Result<Vec<u64>, PhraseDrillError> {
        self.run("read", |connection| {
            let mut statement = connection.prepare(
                "SELECT s.id FROM sessions s
                 WHERE s.ended_at IS NOT NULL AND s.started_at >= ?1
                   AND (NOT EXISTS (SELECT 1 FROM phrase_drills d WHERE d.session_id = s.id)
                        OR EXISTS (SELECT 1 FROM phrase_drills d
                                   WHERE d.session_id = s.id AND d.status = 'pending'))
                 ORDER BY s.id DESC",
            )?;
            let ids = statement
                .query_map([since_ms], |row| row.get::<_, i64>(0))?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(ids.into_iter().map(to_id).collect())
        })
    }

    fn finished_keys(&self, session_id: u64) -> Result<HashSet<String>, PhraseDrillError> {
        self.run("read", |connection| {
            let mut statement = connection.prepare(
                "SELECT phrase_key FROM phrase_drills
                 WHERE session_id = ?1 AND status != 'pending'",
            )?;
            let keys = statement
                .query_map([sql_id(session_id)], |row| row.get::<_, String>(0))?
                .collect::<Result<HashSet<_>, _>>()?;
            Ok(keys)
        })
    }
}

impl DrillStore for SessionDrillStore {
    fn next_work(&self, since_ms: i64) -> Result<Option<SessionWork>, PhraseDrillError> {
        for session_id in self.unprepared_sessions(since_ms)? {
            let Some(phrases) = self.phrases_of(session_id)? else {
                continue;
            };
            let done = self.finished_keys(session_id)?;
            let missing: Vec<DrillPhrase> = phrases
                .into_iter()
                .filter(|phrase| !done.contains(&phrase.key))
                .collect();
            if !missing.is_empty() {
                return Ok(Some(SessionWork {
                    session_id,
                    phrases: missing,
                }));
            }
        }
        Ok(None)
    }

    fn phrase_count(&self, session_id: u64) -> Result<Option<usize>, PhraseDrillError> {
        Ok(self.phrases_of(session_id)?.map(|phrases| phrases.len()))
    }

    fn save(
        &self,
        session_id: u64,
        drills: &[DrillSave],
        now_ms: i64,
    ) -> Result<(), PhraseDrillError> {
        self.run("save", |connection| {
            let transaction = connection.transaction()?;
            for drill in drills {
                let (status, content) = match &drill.content {
                    Some(content) => (DrillStatus::Ready, Some(json(content)?)),
                    None => (DrillStatus::Failed, None),
                };
                transaction.execute(
                    "INSERT INTO phrase_drills
                        (session_id, phrase_key, position, phrase, said, status, content_json, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                     ON CONFLICT(session_id, phrase_key) DO UPDATE SET
                        position = excluded.position, phrase = excluded.phrase,
                        said = excluded.said, status = excluded.status,
                        content_json = excluded.content_json, updated_at = excluded.updated_at
                     WHERE phrase_drills.status != 'ready'",
                    params![
                        sql_id(session_id),
                        drill.phrase.key,
                        i64::try_from(drill.phrase.position).unwrap_or(i64::MAX),
                        drill.phrase.phrase,
                        drill.phrase.said,
                        status.as_str(),
                        content,
                        now_ms
                    ],
                )?;
            }
            transaction.commit()
        })
    }

    fn drills(&self, session_id: u64) -> Result<Vec<DrillRecord>, PhraseDrillError> {
        self.run("read", |connection| {
            let mut statement = connection.prepare(
                "SELECT phrase_key, phrase, said, position, status, content_json, updated_at
                 FROM phrase_drills WHERE session_id = ?1 ORDER BY position, phrase_key",
            )?;
            let rows = statement.query_map([sql_id(session_id)], |row| {
                let content: Option<String> = row.get(5)?;
                Ok(DrillRecord {
                    key: row.get(0)?,
                    phrase: row.get(1)?,
                    said: row.get(2)?,
                    position: usize::try_from(row.get::<_, i64>(3)?).unwrap_or(0),
                    status: DrillStatus::parse(&row.get::<_, String>(4)?),
                    content: content
                        .and_then(|text| serde_json::from_str::<DrillContent>(&text).ok()),
                    updated_at: row.get(6)?,
                })
            })?;
            rows.collect()
        })
    }

    fn attempts(&self, session_id: u64) -> Result<Vec<StepAttempt>, PhraseDrillError> {
        self.run("read", |connection| {
            let mut statement = connection.prepare(
                "SELECT phrase_key, step, try_number, passed, created_at
                 FROM phrase_drill_attempts WHERE session_id = ?1 ORDER BY id",
            )?;
            let rows = statement.query_map([sql_id(session_id)], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            })?;
            let mut attempts = Vec::new();
            for row in rows {
                let (phrase_key, step, try_number, passed, created_at) = row?;
                if let Some(step) = DrillStep::parse(&step) {
                    attempts.push(StepAttempt {
                        phrase_key,
                        step,
                        try_number: u8::try_from(try_number).unwrap_or(1),
                        passed: passed != 0,
                        created_at,
                    });
                }
            }
            Ok(attempts)
        })
    }

    fn record_attempt(
        &self,
        session_id: u64,
        attempt: &StepAttempt,
    ) -> Result<(), PhraseDrillError> {
        self.run("save", |connection| {
            connection.execute(
                "INSERT INTO phrase_drill_attempts
                    (session_id, phrase_key, step, try_number, passed, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    sql_id(session_id),
                    attempt.phrase_key,
                    attempt.step.as_str(),
                    i64::from(attempt.try_number),
                    i64::from(attempt.passed),
                    attempt.created_at
                ],
            )?;
            Ok(())
        })
    }

    fn ready_sessions(&self, since_ms: i64) -> Result<Vec<u64>, PhraseDrillError> {
        self.run("read", |connection| {
            let mut statement = connection.prepare(
                "SELECT DISTINCT d.session_id FROM phrase_drills d
                 JOIN sessions s ON s.id = d.session_id
                 WHERE d.status = 'ready' AND s.started_at >= ?1
                 ORDER BY d.session_id DESC",
            )?;
            let ids = statement
                .query_map([since_ms], |row| row.get::<_, i64>(0))?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(ids.into_iter().map(to_id).collect())
        })
    }

    fn reset_failed(&self, session_id: u64, now_ms: i64) -> Result<usize, PhraseDrillError> {
        self.run("save", |connection| {
            connection.execute(
                "UPDATE phrase_drills SET status = 'pending', content_json = NULL, updated_at = ?2
                 WHERE session_id = ?1 AND status = 'failed'",
                params![sql_id(session_id), now_ms],
            )
        })
    }

    fn translation(
        &self,
        session_id: u64,
        phrase_key: &str,
    ) -> Result<Option<PhraseTranslation>, PhraseDrillError> {
        self.run("read", |connection| {
            let row = connection.query_row(
                "SELECT translation_language, translation FROM phrase_drills
                 WHERE session_id = ?1 AND phrase_key = ?2",
                params![sql_id(session_id), phrase_key],
                |row| {
                    Ok((
                        row.get::<_, Option<String>>(0)?,
                        row.get::<_, Option<String>>(1)?,
                    ))
                },
            );
            match row {
                Ok((Some(native_language), Some(translation))) => Ok(Some(PhraseTranslation {
                    native_language,
                    translation,
                })),
                Ok(_) | Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
                Err(error) => Err(error),
            }
        })
    }

    fn save_translation(
        &self,
        session_id: u64,
        phrase_key: &str,
        translation: &PhraseTranslation,
    ) -> Result<(), PhraseDrillError> {
        self.run("save", |connection| {
            connection.execute(
                "UPDATE phrase_drills SET translation_language = ?3, translation = ?4
                 WHERE session_id = ?1 AND phrase_key = ?2",
                params![
                    sql_id(session_id),
                    phrase_key,
                    translation.native_language,
                    translation.translation
                ],
            )?;
            Ok(())
        })
    }
}
