use crate::conversation::SessionStore;
use crate::mistakes::turn_question;
use crate::providers::TurnFeedback;
use crate::say_better::domain::schedule::Review;
use crate::say_better::domain::selection::Candidate;
use crate::say_better::error::SayBetterError;
use crate::say_better::ports::ReviewStore;
use rusqlite::{params, Connection, OptionalExtension, Row};

const CANDIDATES: &str = "SELECT t.session_id, t.sequence, t.user_transcript, f.feedback_json,
        r.passes, r.interval_days, r.due_day, r.last_pass_day,
        EXISTS(SELECT 1 FROM learning_usage_events e
               WHERE e.session_id = t.session_id AND e.sequence = t.sequence
                 AND e.item_type = 'phrase' AND e.outcome = 'correct'),
        COALESCE(r.is_done, 0)
     FROM turn_feedback f
     JOIN turns t ON t.session_id = f.session_id AND t.sequence = f.sequence
     JOIN sessions s ON s.id = t.session_id
     LEFT JOIN say_better_reviews r ON r.session_id = t.session_id AND r.sequence = t.sequence
     WHERE";

const UNFINISHED: &str = "s.started_at < ?1 AND COALESCE(r.is_done, 0) = 0";

#[derive(Clone)]
pub struct SessionReviewStore {
    sessions: SessionStore,
}

impl SessionReviewStore {
    pub fn new(sessions: SessionStore) -> Self {
        Self { sessions }
    }

    fn run<T>(
        &self,
        operation: &'static str,
        work: impl FnOnce(&mut Connection) -> rusqlite::Result<T>,
    ) -> Result<T, SayBetterError> {
        self.sessions
            .with_connection(work)
            .map_err(SayBetterError::storage(operation))
    }
}

fn candidate_of(connection: &Connection, row: &Row<'_>) -> rusqlite::Result<Option<Candidate>> {
    let session_id: i64 = row.get(0)?;
    let sequence: i64 = row.get(1)?;
    let feedback_json: String = row.get(3)?;
    let Ok(feedback) = serde_json::from_str::<TurnFeedback>(&feedback_json) else {
        return Ok(None);
    };
    let review = match row.get::<_, Option<i64>>(4)? {
        Some(passes) => Some(Review {
            passes: u8::try_from(passes).unwrap_or(u8::MAX),
            interval_days: u32::try_from(row.get::<_, i64>(5)?).unwrap_or(1),
            due_day: row.get(6)?,
            last_pass_day: row.get(7)?,
            is_done: row.get(9)?,
        }),
        None => None,
    };
    Ok(Some(Candidate {
        session_id: u64::try_from(session_id).unwrap_or(0),
        sequence: usize::try_from(sequence).unwrap_or(0),
        question: turn_question(connection, session_id, sequence)?,
        said: row.get(2)?,
        feedback,
        review,
        has_win: row.get(8)?,
    }))
}

fn read_candidates(
    connection: &Connection,
    sql: &str,
    parameters: impl rusqlite::Params,
) -> rusqlite::Result<Vec<Candidate>> {
    let mut statement = connection.prepare(sql)?;
    let mut rows = statement.query(parameters)?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        if let Some(candidate) = candidate_of(connection, row)? {
            found.push(candidate);
        }
    }
    Ok(found)
}

impl ReviewStore for SessionReviewStore {
    fn candidates(&self, before_ms: i64) -> Result<Vec<Candidate>, SayBetterError> {
        self.run("read", |connection| {
            read_candidates(
                connection,
                &format!("{CANDIDATES} {UNFINISHED}"),
                params![before_ms],
            )
        })
    }

    fn session_candidates(&self, session_id: u64) -> Result<Vec<Candidate>, SayBetterError> {
        self.run("read", |connection| {
            read_candidates(
                connection,
                &format!("{CANDIDATES} t.session_id = ?1"),
                params![i64::try_from(session_id).unwrap_or(i64::MAX)],
            )
        })
    }

    fn candidates_since(&self, since_ms: i64) -> Result<Vec<Candidate>, SayBetterError> {
        self.run("read", |connection| {
            read_candidates(
                connection,
                &format!("{CANDIDATES} s.started_at >= ?1"),
                params![since_ms],
            )
        })
    }

    fn any_candidate(
        &self,
        session_id: u64,
        sequence: usize,
    ) -> Result<Option<Candidate>, SayBetterError> {
        self.run("read", |connection| {
            let sql = format!("{CANDIDATES} t.session_id = ?1 AND t.sequence = ?2");
            let mut statement = connection.prepare(&sql)?;
            let mut rows = statement.query(params![
                i64::try_from(session_id).unwrap_or(i64::MAX),
                i64::try_from(sequence).unwrap_or(i64::MAX),
            ])?;
            match rows.next()? {
                Some(row) => candidate_of(connection, row),
                None => Ok(None),
            }
        })
    }

    fn candidate(
        &self,
        session_id: u64,
        sequence: usize,
        before_ms: i64,
    ) -> Result<Option<Candidate>, SayBetterError> {
        self.run("read", |connection| {
            let sql =
                format!("{CANDIDATES} {UNFINISHED} AND t.session_id = ?2 AND t.sequence = ?3");
            let mut statement = connection.prepare(&sql)?;
            let mut rows = statement.query(params![
                before_ms,
                i64::try_from(session_id).unwrap_or(i64::MAX),
                i64::try_from(sequence).unwrap_or(i64::MAX),
            ])?;
            match rows.next()? {
                Some(row) => candidate_of(connection, row),
                None => Ok(None),
            }
        })
    }

    fn save(
        &self,
        session_id: u64,
        sequence: usize,
        review: &Review,
    ) -> Result<(), SayBetterError> {
        self.run("save", |connection| {
            connection.execute(
                "INSERT INTO say_better_reviews
                    (session_id, sequence, passes, interval_days, due_day, last_pass_day, is_done)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(session_id, sequence) DO UPDATE SET
                    passes = excluded.passes, interval_days = excluded.interval_days,
                    due_day = excluded.due_day, last_pass_day = excluded.last_pass_day,
                    is_done = excluded.is_done",
                params![
                    i64::try_from(session_id).unwrap_or(i64::MAX),
                    i64::try_from(sequence).unwrap_or(i64::MAX),
                    i64::from(review.passes),
                    i64::from(review.interval_days),
                    review.due_day,
                    review.last_pass_day,
                    review.is_done,
                ],
            )?;
            Ok(())
        })
    }

    fn utc_offset_ms(&self, at_ms: i64) -> Result<i64, SayBetterError> {
        self.run("read", |connection| {
            let seconds = at_ms.div_euclid(1000);
            let local: i64 = connection
                .query_row(
                    "SELECT CAST(strftime('%s', ?1, 'unixepoch', 'localtime') AS INTEGER)",
                    [seconds],
                    |row| row.get(0),
                )
                .optional()?
                .unwrap_or(seconds);
            Ok((local - seconds) * 1000)
        })
    }
}
