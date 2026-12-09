use crate::conversation::SessionStore;
use crate::crutches::domain::counting::ConversationText;
use crate::crutches::domain::shape::ShapeSource;
use crate::crutches::domain::target::TargetRecord;
use crate::crutches::domain::verdict::Verdict;
use crate::crutches::domain::view::AnswerShape;
use crate::crutches::error::CrutchError;
use crate::crutches::ports::{CrutchStore, NewTarget};
use rusqlite::{params, Connection, OptionalExtension};

const CONVERSATIONS_READ: i64 = 30;
const WORD_CHOICE: &str = "word_choice";

#[derive(Clone)]
pub struct SessionCrutchStore {
    sessions: SessionStore,
}

impl SessionCrutchStore {
    pub fn new(sessions: SessionStore) -> Self {
        Self { sessions }
    }

    fn run<T>(
        &self,
        operation: &'static str,
        work: impl FnOnce(&mut Connection) -> rusqlite::Result<T>,
    ) -> Result<T, CrutchError> {
        self.sessions
            .with_connection(work)
            .map_err(CrutchError::storage(operation))
    }
}

fn sql_id(id: u64) -> i64 {
    i64::try_from(id).unwrap_or(i64::MAX)
}

fn to_id(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

fn read_conversations(
    connection: &Connection,
    up_to_session_id: i64,
) -> rusqlite::Result<Vec<ConversationText>> {
    let mut statement = connection.prepare(
        "SELECT t.session_id, t.user_transcript FROM turns t
         WHERE t.session_id IN (
           SELECT id FROM sessions
           WHERE ended_at IS NOT NULL AND is_mistake_practice = 0 AND mode <> 'retelling'
             AND id <= ?1
           ORDER BY id DESC LIMIT ?2)
         ORDER BY t.session_id, t.sequence",
    )?;
    let rows = statement.query_map(params![up_to_session_id, CONVERSATIONS_READ], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut conversations: Vec<ConversationText> = Vec::new();
    for row in rows {
        let (session_id, answer) = row?;
        let session_id = to_id(session_id);
        match conversations.last_mut() {
            Some(last) if last.session_id == session_id => last.answers.push(answer),
            _ => conversations.push(ConversationText {
                session_id,
                answers: vec![answer],
            }),
        }
    }
    Ok(conversations)
}

fn read_verdicts(connection: &Connection) -> rusqlite::Result<Vec<Verdict>> {
    let mut statement = connection.prepare(
        "SELECT phrase, is_crutch, why, situation, replacements, calque_json FROM crutch_verdicts
         ORDER BY phrase",
    )?;
    let rows = statement.query_map([], |row| {
        let replacements: String = row.get(4)?;
        Ok(Verdict {
            phrase: row.get(0)?,
            is_crutch: row.get::<_, i64>(1)? != 0,
            why: row.get(2)?,
            situation: row.get(3)?,
            replacements: serde_json::from_str(&replacements).unwrap_or_default(),
            calque: row
                .get::<_, Option<String>>(5)?
                .and_then(|text| serde_json::from_str(&text).ok()),
        })
    })?;
    rows.collect()
}

fn read_targets(connection: &Connection) -> rusqlite::Result<Vec<TargetRecord>> {
    read_target_rows(
        connection,
        "SELECT id, phrase, mistake_id, from_session_id,
                date(started_at / 1000, 'unixepoch', 'localtime'), done_session_id, done_at
         FROM crutch_targets ORDER BY id",
    )
}

fn read_connector_targets(connection: &Connection) -> rusqlite::Result<Vec<TargetRecord>> {
    read_target_rows(
        connection,
        "SELECT id, word, NULL, from_session_id,
                date(started_at / 1000, 'unixepoch', 'localtime'), done_session_id, done_at
         FROM connector_targets ORDER BY id",
    )
}

fn read_target_rows(connection: &Connection, sql: &str) -> rusqlite::Result<Vec<TargetRecord>> {
    let mut statement = connection.prepare(sql)?;
    let rows = statement.query_map([], |row| {
        Ok(TargetRecord {
            id: to_id(row.get(0)?),
            phrase: row.get(1)?,
            mistake_id: row.get::<_, Option<i64>>(2)?.map(to_id),
            from_session_id: to_id(row.get(3)?),
            since: row.get(4)?,
            done_session_id: row.get::<_, Option<i64>>(5)?.map(to_id),
            done_at: row.get(6)?,
        })
    })?;
    rows.collect()
}

fn read_shape_sources(
    connection: &Connection,
    session_id: i64,
) -> rusqlite::Result<Vec<ShapeSource>> {
    let mut statement = connection.prepare(
        "SELECT t.sequence, COALESCE(p.assistant_question, s.opening_question), t.user_transcript
         FROM turns t
         JOIN sessions s ON s.id = t.session_id
         LEFT JOIN turns p ON p.session_id = t.session_id AND p.sequence = t.sequence - 1
         WHERE t.session_id = ?1 AND TRIM(t.user_transcript) <> ''
         ORDER BY t.sequence",
    )?;
    let rows = statement.query_map([session_id], |row| {
        Ok(ShapeSource {
            sequence: u32::try_from(row.get::<_, i64>(0)?).unwrap_or(0),
            question: row.get(1)?,
            answer: row.get(2)?,
        })
    })?;
    rows.collect()
}

fn insert_mistake(
    connection: &Connection,
    target: &NewTarget,
    now_ms: i64,
) -> rusqlite::Result<i64> {
    let key = format!("crutch:{}", target.phrase);
    connection.execute(
        "INSERT OR IGNORE INTO mistakes (normalized_key, category, original_example,
             corrected_example, explanation, last_seen_at, next_review_at, status, rule_key)
         VALUES (?1, 'crutch', ?2, ?3, ?4, ?5, ?5, 'new', ?6)",
        params![
            key,
            target.original_example,
            target.corrected_example,
            target.explanation,
            now_ms,
            WORD_CHOICE
        ],
    )?;
    connection.query_row(
        "SELECT id FROM mistakes WHERE normalized_key = ?1",
        [key],
        |row| row.get(0),
    )
}

impl CrutchStore for SessionCrutchStore {
    fn conversations(&self, up_to_session_id: u64) -> Result<Vec<ConversationText>, CrutchError> {
        self.run("read", |connection| {
            read_conversations(connection, sql_id(up_to_session_id))
        })
    }

    fn verdicts(&self) -> Result<Vec<Verdict>, CrutchError> {
        self.run("read", |connection| read_verdicts(connection))
    }

    fn native_language(&self) -> Result<String, CrutchError> {
        self.sessions
            .translation_settings()
            .map(|settings| settings.native_language)
            .map_err(|source| CrutchError::Storage {
                operation: "read",
                source: Box::new(source),
            })
    }

    fn save_verdicts(&self, verdicts: &[Verdict], now_ms: i64) -> Result<(), CrutchError> {
        self.run("save", |connection| {
            let transaction = connection.transaction()?;
            for verdict in verdicts {
                let replacements = serde_json::to_string(&verdict.replacements)
                    .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
                let calque = verdict
                    .calque
                    .as_ref()
                    .map(serde_json::to_string)
                    .transpose()
                    .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
                transaction.execute(
                    "INSERT OR IGNORE INTO crutch_verdicts
                         (phrase, is_crutch, why, situation, replacements, calque_json, judged_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![
                        verdict.phrase,
                        i64::from(verdict.is_crutch),
                        verdict.why,
                        verdict.situation,
                        replacements,
                        calque,
                        now_ms
                    ],
                )?;
            }
            transaction.commit()
        })
    }

    fn targets(&self) -> Result<Vec<TargetRecord>, CrutchError> {
        self.run("read", |connection| read_targets(connection))
    }

    fn start_target(&self, target: &NewTarget, now_ms: i64) -> Result<(), CrutchError> {
        self.run("save", |connection| {
            let transaction = connection.transaction()?;
            let mistake_id = insert_mistake(&transaction, target, now_ms)?;
            transaction.execute(
                "INSERT INTO crutch_targets (phrase, mistake_id, from_session_id, started_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    target.phrase,
                    mistake_id,
                    sql_id(target.from_session_id),
                    now_ms
                ],
            )?;
            transaction.commit()
        })
    }

    fn complete_target(
        &self,
        target_id: u64,
        done_session_id: u64,
        now_ms: i64,
    ) -> Result<(), CrutchError> {
        self.run("save", |connection| {
            let transaction = connection.transaction()?;
            let mistake_id: Option<i64> = transaction
                .query_row(
                    "SELECT mistake_id FROM crutch_targets WHERE id = ?1 AND done_at IS NULL",
                    [sql_id(target_id)],
                    |row| row.get(0),
                )
                .optional()?
                .flatten();
            transaction.execute(
                "UPDATE crutch_targets SET done_session_id = ?2, done_at = ?3
                 WHERE id = ?1 AND done_at IS NULL",
                params![sql_id(target_id), sql_id(done_session_id), now_ms],
            )?;
            if let Some(mistake_id) = mistake_id {
                transaction.execute(
                    "UPDATE mistakes SET fixed_at = ?2 WHERE id = ?1 AND fixed_at IS NULL",
                    params![mistake_id, now_ms],
                )?;
            }
            transaction.commit()
        })
    }

    fn connector_targets(&self) -> Result<Vec<TargetRecord>, CrutchError> {
        self.run("read", |connection| read_connector_targets(connection))
    }

    fn start_connector_target(
        &self,
        word: &str,
        from_session_id: u64,
        now_ms: i64,
    ) -> Result<(), CrutchError> {
        self.run("save", |connection| {
            connection.execute(
                "INSERT INTO connector_targets (word, from_session_id, started_at)
                 VALUES (?1, ?2, ?3)",
                params![word, sql_id(from_session_id), now_ms],
            )?;
            Ok(())
        })
    }

    fn complete_connector_target(
        &self,
        target_id: u64,
        done_session_id: u64,
        now_ms: i64,
    ) -> Result<(), CrutchError> {
        self.run("save", |connection| {
            connection.execute(
                "UPDATE connector_targets SET done_session_id = ?2, done_at = ?3
                 WHERE id = ?1 AND done_at IS NULL",
                params![sql_id(target_id), sql_id(done_session_id), now_ms],
            )?;
            Ok(())
        })
    }

    fn shape_sources(&self, session_id: u64) -> Result<Vec<ShapeSource>, CrutchError> {
        self.run("read", |connection| {
            read_shape_sources(connection, sql_id(session_id))
        })
    }

    fn answer_shape(&self, session_id: u64) -> Result<Option<AnswerShape>, CrutchError> {
        self.run("read", |connection| {
            let json: Option<String> = connection
                .query_row(
                    "SELECT shape_json FROM answer_shapes WHERE session_id = ?1",
                    [sql_id(session_id)],
                    |row| row.get(0),
                )
                .optional()?;
            Ok(json.and_then(|text| serde_json::from_str(&text).ok()))
        })
    }

    fn save_answer_shape(
        &self,
        session_id: u64,
        shape: &AnswerShape,
        now_ms: i64,
    ) -> Result<(), CrutchError> {
        self.run("save", |connection| {
            let json = serde_json::to_string(shape)
                .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
            connection.execute(
                "INSERT OR IGNORE INTO answer_shapes (session_id, sequence, shape_json, created_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![sql_id(session_id), shape.sequence, json, now_ms],
            )?;
            Ok(())
        })
    }
}
