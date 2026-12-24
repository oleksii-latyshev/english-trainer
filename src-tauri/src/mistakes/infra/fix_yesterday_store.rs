use super::practice_store::{apply, local_offset_ms, read_progress};
use super::sqlite_store::{
    from_json, json, latest_occurrence, question_for, sql_id, to_id, SessionMistakeStore,
};
use crate::mistakes::domain::fix_yesterday::{
    calque_items, FixAttempt, FixCandidate, FixEntry, FixOutcome, SaidAloud, SettledFix,
};
use crate::mistakes::domain::ladder::{Progress, ScheduleUpdate};
use crate::mistakes::domain::lesson::WordRange;
use crate::mistakes::domain::lock_in::{LockInCandidate, LockInItem};
use crate::mistakes::domain::practice::{CandidateLesson, InputKind};
use crate::mistakes::domain::rules::RuleKey;
use crate::mistakes::error::MistakesError;
use crate::mistakes::ports::FixYesterdayStore;
use rusqlite::{params, Connection, OptionalExtension};

const SHOWN: &str = "shown";

const CANDIDATES: &str = "SELECT * FROM (
    SELECT m.id, m.rule_key, m.next_review_at, m.original_example, m.corrected_example,
           m.explanation AS review_explanation,
           l.state, l.explanation AS lesson_explanation, l.gaps_json, l.accepted_json,
           l.situations_json, l.contrast_json, l.calque_json,
           (SELECT COUNT(DISTINCT o.session_id) FROM mistake_occurrences o
              JOIN mistakes p ON p.id = o.mistake_id
             WHERE p.rule_key = m.rule_key AND p.status != 'archived') AS rule_conversations,
           EXISTS (SELECT 1 FROM mistake_occurrences o
                    WHERE o.mistake_id = m.id AND o.session_id = ?2) AS from_last_lesson
      FROM mistakes m LEFT JOIN mistake_lessons l ON l.mistake_id = m.id
     WHERE m.status != 'archived' AND m.fixed_at IS NULL)
 WHERE next_review_at <= ?1 OR rule_conversations > 1 OR from_last_lesson
 ORDER BY id";

const CALQUES: &str =
    "SELECT m.id, m.rule_key, m.next_review_at, m.original_example, m.corrected_example,
           m.explanation AS review_explanation,
           l.state, l.explanation AS lesson_explanation, l.gaps_json, l.accepted_json,
           l.situations_json, l.contrast_json, l.calque_json, 1, 0
      FROM mistakes m JOIN mistake_lessons l ON l.mistake_id = m.id
     WHERE m.status != 'archived' AND l.state = 'ready' AND l.calque_json IS NOT NULL
       AND m.last_seen_at >= ?1
     ORDER BY m.last_seen_at DESC, m.id DESC";

const LAST_LESSON: &str = "SELECT session_id FROM lessons
  WHERE day < ?1 AND session_id IS NOT NULL ORDER BY day DESC LIMIT 1";

struct CandidateRow {
    id: i64,
    rule: Option<String>,
    next_review_at: i64,
    said: String,
    corrected: String,
    review_explanation: String,
    state: Option<String>,
    explanation: Option<String>,
    gaps: Option<String>,
    accepted: Option<String>,
    situations: Option<String>,
    contrast: Option<String>,
    calque: Option<String>,
    rule_conversations: i64,
    from_last_lesson: bool,
}

fn candidate_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CandidateRow> {
    Ok(CandidateRow {
        id: row.get(0)?,
        rule: row.get(1)?,
        next_review_at: row.get(2)?,
        said: row.get(3)?,
        corrected: row.get(4)?,
        review_explanation: row.get(5)?,
        state: row.get(6)?,
        explanation: row.get(7)?,
        gaps: row.get(8)?,
        accepted: row.get(9)?,
        situations: row.get(10)?,
        contrast: row.get(11)?,
        calque: row.get(12)?,
        rule_conversations: row.get(13)?,
        from_last_lesson: row.get(14)?,
    })
}

fn transcript_at(
    connection: &Connection,
    session_id: i64,
    sequence: i64,
) -> rusqlite::Result<String> {
    Ok(connection
        .query_row(
            "SELECT user_transcript FROM turns WHERE session_id = ?1 AND sequence = ?2",
            params![session_id, sequence],
            |row| row.get(0),
        )
        .optional()?
        .unwrap_or_default())
}

fn candidate_of(
    connection: &Connection,
    row: CandidateRow,
    now_ms: i64,
) -> rusqlite::Result<FixCandidate> {
    let (sequence, question, answer) = match latest_occurrence(connection, row.id)? {
        Some(occurrence) => (
            occurrence.sequence,
            question_for(connection, &occurrence)?,
            transcript_at(connection, occurrence.session_id, occurrence.sequence)?,
        ),
        None => (0, String::new(), String::new()),
    };
    let lesson = (row.state.as_deref() == Some("ready")).then(|| CandidateLesson {
        explanation: row.explanation.unwrap_or_default(),
        gaps: from_json::<Vec<WordRange>>(&row.gaps.unwrap_or_default()),
        accepted: from_json(&row.accepted.unwrap_or_default()),
        situations: from_json(&row.situations.unwrap_or_default()),
    });
    Ok(FixCandidate {
        candidate: LockInCandidate {
            mistake_id: to_id(row.id),
            rule_key: row.rule.as_deref().and_then(RuleKey::parse),
            sequence,
            question,
            said: row.said,
            corrected: row.corrected,
            answer,
            review_explanation: row.review_explanation,
            lesson,
            contrast: from_json(&row.contrast.unwrap_or_default()),
            calque: from_json(&row.calque.unwrap_or_default()),
            is_target_phrase: false,
        },
        next_review_at: row.next_review_at,
        is_due: row.next_review_at <= now_ms,
        rule_conversations: u32::try_from(row.rule_conversations).unwrap_or(0),
        from_last_lesson: row.from_last_lesson,
    })
}

fn read_candidates(
    connection: &Connection,
    day: &str,
    now_ms: i64,
) -> rusqlite::Result<Vec<FixCandidate>> {
    let last_lesson: i64 = connection
        .query_row(LAST_LESSON, [day], |row| row.get(0))
        .optional()?
        .unwrap_or(-1);
    let mut statement = connection.prepare(CANDIDATES)?;
    let rows: Vec<CandidateRow> = statement
        .query_map(params![now_ms, last_lesson], candidate_row)?
        .collect::<Result<_, _>>()?;
    rows.into_iter()
        .map(|row| candidate_of(connection, row, now_ms))
        .collect()
}

fn read_calques(
    connection: &Connection,
    since_ms: i64,
    now_ms: i64,
) -> rusqlite::Result<Vec<FixCandidate>> {
    let mut statement = connection.prepare(CALQUES)?;
    let rows: Vec<CandidateRow> = statement
        .query_map([since_ms], candidate_row)?
        .collect::<Result<_, _>>()?;
    rows.into_iter()
        .map(|row| candidate_of(connection, row, now_ms))
        .collect()
}

impl SessionMistakeStore {
    pub fn recent_calques(
        &self,
        since_ms: i64,
        now_ms: i64,
    ) -> Result<Vec<LockInItem>, MistakesError> {
        self.run("read", |connection| {
            read_calques(connection, since_ms, now_ms)
        })
        .map(calque_items)
    }
}

fn item_from(text: &str) -> rusqlite::Result<LockInItem> {
    serde_json::from_str(text).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(1, rusqlite::types::Type::Text, Box::new(error))
    })
}

fn entry_of(row: &rusqlite::Row<'_>) -> rusqlite::Result<FixEntry> {
    let answered_at: Option<i64> = row.get(6)?;
    let said_at: Option<i64> = row.get(9)?;
    let fix = match answered_at {
        Some(_) => Some(FixAttempt {
            input: InputKind::parse(&row.get::<_, Option<String>>(2)?.unwrap_or_default()),
            answer: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
            outcome: match row.get::<_, Option<bool>>(4)? {
                Some(true) => FixOutcome::Passed,
                Some(false) => FixOutcome::Missed,
                None => FixOutcome::Checking,
            },
            check_note: row.get(10)?,
            new_step: row
                .get::<_, Option<i64>>(5)?
                .and_then(|step| u8::try_from(step).ok()),
        }),
        None => None,
    };
    let said = match said_at {
        Some(_) => Some(SaidAloud {
            heard: row.get(7)?,
            passed: row.get::<_, Option<i64>>(8)? == Some(1),
        }),
        None => None,
    };
    Ok(FixEntry {
        position: u32::try_from(row.get::<_, i64>(0)?).unwrap_or(0),
        item: item_from(&row.get::<_, String>(1)?)?,
        fix,
        said,
    })
}

fn read_entries(connection: &Connection, day: &str) -> rusqlite::Result<Vec<FixEntry>> {
    let mut statement = connection.prepare(
        "SELECT position, item_json, input, answer, passed, new_step, answered_at,
                heard, said_passed, said_at, check_note
         FROM fix_yesterday_items WHERE day = ?1 ORDER BY position",
    )?;
    let rows = statement.query_map([day], entry_of)?;
    rows.collect()
}

impl FixYesterdayStore for SessionMistakeStore {
    fn today(&self) -> Result<String, MistakesError> {
        self.run("read", |connection| {
            connection.query_row("SELECT date('now', 'localtime')", [], |row| row.get(0))
        })
    }

    fn fix_candidates(&self, day: &str, now_ms: i64) -> Result<Vec<FixCandidate>, MistakesError> {
        self.run("read", |connection| {
            read_candidates(connection, day, now_ms)
        })
    }

    fn fix_entries(&self, day: &str) -> Result<Vec<FixEntry>, MistakesError> {
        self.run("read", |connection| read_entries(connection, day))
    }

    fn create_fix_entries(
        &self,
        day: &str,
        items: &[LockInItem],
        now_ms: i64,
    ) -> Result<Vec<FixEntry>, MistakesError> {
        self.run("save", |connection| {
            let transaction = connection.transaction()?;
            for (position, item) in items.iter().enumerate() {
                transaction.execute(
                    "INSERT OR IGNORE INTO fix_yesterday_items
                        (day, position, mistake_id, item_json, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![
                        day,
                        i64::try_from(position).unwrap_or(i64::MAX),
                        sql_id(item.mistake_id),
                        json(item)?,
                        now_ms
                    ],
                )?;
            }
            let entries = read_entries(&transaction, day)?;
            transaction.commit()?;
            Ok(entries)
        })
    }

    fn save_fix(
        &self,
        day: &str,
        entry: &FixEntry,
        fix: &FixAttempt,
        update: Option<ScheduleUpdate>,
        now_ms: i64,
    ) -> Result<bool, MistakesError> {
        self.run("save", |connection| {
            let transaction = connection.transaction()?;
            let saved = transaction.execute(
                "UPDATE fix_yesterday_items
                    SET input = ?3, answer = ?4, passed = ?5, new_step = ?6, answered_at = ?7
                  WHERE day = ?1 AND position = ?2 AND answered_at IS NULL",
                params![
                    day,
                    i64::from(entry.position),
                    fix.input.map_or(SHOWN, InputKind::as_str),
                    fix.answer,
                    match fix.outcome {
                        FixOutcome::Passed => Some(true),
                        FixOutcome::Missed => Some(false),
                        FixOutcome::Checking => None,
                    },
                    fix.new_step.map(i64::from),
                    now_ms
                ],
            )? > 0;
            if let (true, Some(update)) = (saved, update) {
                apply(&transaction, entry.item.mistake_id, &update)?;
            }
            transaction.commit()?;
            Ok(saved)
        })
    }

    fn settle_fix(
        &self,
        day: &str,
        entry: &FixEntry,
        settled: &SettledFix,
        update: Option<ScheduleUpdate>,
    ) -> Result<bool, MistakesError> {
        self.run("save", |connection| {
            let transaction = connection.transaction()?;
            let saved = transaction.execute(
                "UPDATE fix_yesterday_items SET passed = ?3, new_step = ?4, check_note = ?5
                  WHERE day = ?1 AND position = ?2 AND answered_at IS NOT NULL AND passed IS NULL",
                params![
                    day,
                    i64::from(entry.position),
                    settled.passed,
                    settled.new_step.map(i64::from),
                    settled.note
                ],
            )? > 0;
            if let (true, Some(update)) = (saved, update) {
                apply(&transaction, entry.item.mistake_id, &update)?;
            }
            transaction.commit()?;
            Ok(saved)
        })
    }

    fn save_said(
        &self,
        day: &str,
        position: u32,
        said: &SaidAloud,
        now_ms: i64,
    ) -> Result<bool, MistakesError> {
        self.run("save", |connection| {
            Ok(connection.execute(
                "UPDATE fix_yesterday_items SET heard = ?3, said_passed = ?4, said_at = ?5
                  WHERE day = ?1 AND position = ?2 AND answered_at IS NOT NULL AND said_at IS NULL",
                params![
                    day,
                    i64::from(position),
                    said.heard,
                    i64::from(said.passed),
                    now_ms
                ],
            )? > 0)
        })
    }

    fn ladder_progress(&self, mistake_id: u64) -> Result<Option<Progress>, MistakesError> {
        self.run("read", |connection| read_progress(connection, mistake_id))
    }

    fn local_offset_ms(&self, at_ms: i64) -> Result<i64, MistakesError> {
        self.run("read", |connection| local_offset_ms(connection, at_ms))
    }

    fn tomorrow(&self) -> Result<String, MistakesError> {
        self.run("read", |connection| {
            connection.query_row("SELECT date('now', 'localtime', '+1 day')", [], |row| {
                row.get(0)
            })
        })
    }

    fn record_miss(&self, mistake_id: u64, update: &ScheduleUpdate) -> Result<(), MistakesError> {
        self.run("save", |connection| apply(connection, mistake_id, update))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::SessionDatabase;

    #[test]
    fn the_candidate_query_runs_on_the_current_schema() {
        let db = SessionDatabase::open_in_memory().unwrap();
        assert!(read_candidates(db.connection(), "2026-12-11", 0)
            .unwrap()
            .is_empty());
        assert!(read_entries(db.connection(), "2026-12-11")
            .unwrap()
            .is_empty());
    }
}
