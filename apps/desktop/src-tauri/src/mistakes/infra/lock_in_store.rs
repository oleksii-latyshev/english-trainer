use super::practice_store::{apply, local_offset_ms, read_progress};
use super::sqlite_store::{
    from_json, json, question_for, sql_id, to_id, Occurrence, SessionMistakeStore,
};
use crate::mistakes::domain::ladder::{Progress, ScheduleUpdate};
use crate::mistakes::domain::lesson::WordRange;
use crate::mistakes::domain::lock_in::{LockInAttempt, LockInCandidate, LockInItem, LockInRecord};
use crate::mistakes::domain::practice::{CandidateLesson, InputKind};
use crate::mistakes::domain::rules::RuleKey;
use crate::mistakes::error::MistakesError;
use crate::mistakes::ports::{
    LockInCandidates, LockInFinish, LockInStore, NewLockInAttempt, NewSelfFix, StoredSelfFix,
};
use rusqlite::{params, Connection, OptionalExtension};

const SHOWN: &str = "shown";

const CANDIDATES: &str = "SELECT m.id, m.rule_key, o.sequence, m.original_example,
        m.corrected_example, m.explanation,
        l.state, l.explanation, l.gaps_json, l.accepted_json, l.situations_json,
        l.contrast_json, l.calque_json, (SELECT t.user_transcript FROM turns t
                          WHERE t.session_id = o.session_id AND t.sequence = o.sequence)
     FROM mistake_occurrences o
     JOIN mistakes m ON m.id = o.mistake_id
     LEFT JOIN mistake_lessons l ON l.mistake_id = m.id
     WHERE o.session_id = ?1 AND m.status != 'archived' AND m.fixed_at IS NULL
     ORDER BY o.sequence, m.id";

type CandidateRow = (
    i64,
    Option<String>,
    i64,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

fn read_candidates(connection: &Connection, session_id: i64) -> rusqlite::Result<LockInCandidates> {
    let mut statement = connection.prepare(CANDIDATES)?;
    let rows: Vec<CandidateRow> = statement
        .query_map([session_id], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
                row.get(7)?,
                row.get(8)?,
                row.get(9)?,
                row.get(10)?,
                row.get(11)?,
                row.get(12)?,
                row.get(13)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    let mut candidates = Vec::with_capacity(rows.len());
    for row in rows {
        let (
            id,
            rule,
            sequence,
            said,
            corrected,
            review,
            state,
            explanation,
            gaps,
            accepted,
            situations,
            contrast,
            calque,
            answer,
        ) = row;
        let question = question_for(
            connection,
            &Occurrence {
                session_id,
                sequence,
            },
        )?;
        let lesson = (state.as_deref() == Some("ready")).then(|| CandidateLesson {
            explanation: explanation.unwrap_or_default(),
            gaps: from_json::<Vec<WordRange>>(&gaps.unwrap_or_default()),
            accepted: from_json(&accepted.unwrap_or_default()),
            situations: from_json(&situations.unwrap_or_default()),
        });
        candidates.push(LockInCandidate {
            mistake_id: to_id(id),
            rule_key: rule.as_deref().and_then(RuleKey::parse),
            sequence,
            question,
            said,
            corrected,
            answer: answer.unwrap_or_default(),
            review_explanation: review,
            lesson,
            contrast: from_json(&contrast.unwrap_or_default()),
            calque: from_json(&calque.unwrap_or_default()),
            is_target_phrase: false,
        });
    }
    candidates.extend(read_target_candidate(connection, session_id)?);
    let mut statement =
        connection.prepare("SELECT DISTINCT rule_key FROM rule_relapses WHERE session_id = ?1")?;
    let relapsed: Vec<String> = statement
        .query_map([session_id], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    Ok(LockInCandidates {
        candidates,
        relapsed: relapsed
            .iter()
            .filter_map(|rule| RuleKey::parse(rule))
            .collect(),
    })
}

fn read_target_candidate(
    connection: &Connection,
    session_id: i64,
) -> rusqlite::Result<Option<LockInCandidate>> {
    let target: Option<(String, i64, String, String, Option<String>)> = connection
        .query_row(
            "SELECT t.phrase, t.mistake_id, v.why, v.replacements, v.calque_json
             FROM crutch_targets t JOIN crutch_verdicts v ON v.phrase = t.phrase
             WHERE t.mistake_id IS NOT NULL AND v.is_crutch = 1 AND t.from_session_id <= ?1
               AND (t.done_session_id IS NULL OR ?1 <= t.done_session_id)
             ORDER BY t.done_session_id = ?1 DESC, t.id DESC LIMIT 1",
            [session_id],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .optional()?;
    let Some((phrase, mistake_id, why, replacements, calque)) = target else {
        return Ok(None);
    };
    let replacements: Vec<String> = from_json(&replacements);
    let Some((first, others)) = replacements.split_first() else {
        return Ok(None);
    };
    let mut statement = connection.prepare(
        "SELECT sequence, user_transcript FROM turns WHERE session_id = ?1 ORDER BY sequence",
    )?;
    let answers: Vec<(i64, String)> = statement
        .query_map([session_id], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let texts: Vec<String> = answers.iter().map(|(_, text)| text.clone()).collect();
    let Some(example) = crate::crutches::example_in(&texts, &phrase) else {
        return Ok(None);
    };
    let (sequence, answer) = answers[example.answer_index].clone();
    let question = question_for(
        connection,
        &Occurrence {
            session_id,
            sequence,
        },
    )?;
    Ok(Some(LockInCandidate {
        mistake_id: to_id(mistake_id),
        rule_key: Some(RuleKey::WordChoice),
        sequence,
        question,
        said: example.sentence(),
        corrected: example.with(first),
        answer,
        review_explanation: why.clone(),
        lesson: Some(CandidateLesson {
            explanation: why,
            gaps: Vec::new(),
            accepted: others.iter().map(|other| example.with(other)).collect(),
            situations: Vec::new(),
        }),
        contrast: Vec::new(),
        calque: from_json(&calque.unwrap_or_default()),
        is_target_phrase: true,
    }))
}

fn read_attempts(connection: &Connection, lock_in_id: i64) -> rusqlite::Result<Vec<LockInAttempt>> {
    let mut statement = connection.prepare(
        "SELECT id, round, mistake_id, try_number, answer, passed, created_at
         FROM lock_in_attempts WHERE lock_in_id = ?1 ORDER BY id",
    )?;
    let rows = statement.query_map([lock_in_id], |row| {
        Ok(LockInAttempt {
            id: to_id(row.get(0)?),
            round: u8::try_from(row.get::<_, i64>(1)?).unwrap_or(1),
            mistake_id: to_id(row.get(2)?),
            try_number: u8::try_from(row.get::<_, i64>(3)?).unwrap_or(1),
            answer: row.get(4)?,
            passed: row.get::<_, i64>(5)? != 0,
            created_at: row.get(6)?,
        })
    })?;
    rows.collect()
}

fn read_lock_in(
    connection: &Connection,
    filter: &str,
    key: i64,
) -> rusqlite::Result<Option<LockInRecord>> {
    let row = connection
        .query_row(
            &format!(
                "SELECT id, session_id, items_json, created_at, finished_at
                 FROM lock_ins WHERE {filter} = ?1"
            ),
            [key],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, Option<i64>>(4)?,
                ))
            },
        )
        .optional()?;
    let Some((id, session_id, items, created_at, finished_at)) = row else {
        return Ok(None);
    };
    Ok(Some(LockInRecord {
        id: to_id(id),
        session_id: to_id(session_id),
        items: from_json::<Vec<LockInItem>>(&items),
        attempts: read_attempts(connection, id)?,
        created_at,
        finished_at,
    }))
}

impl LockInStore for SessionMistakeStore {
    fn candidates(&self, session_id: u64) -> Result<LockInCandidates, MistakesError> {
        self.run("read", |connection| {
            read_candidates(connection, sql_id(session_id))
        })
    }

    fn lock_in_of(&self, session_id: u64) -> Result<Option<LockInRecord>, MistakesError> {
        self.run("read", |connection| {
            read_lock_in(connection, "session_id", sql_id(session_id))
        })
    }

    fn lock_in(&self, lock_in_id: u64) -> Result<Option<LockInRecord>, MistakesError> {
        self.run("read", |connection| {
            read_lock_in(connection, "id", sql_id(lock_in_id))
        })
    }

    fn create_lock_in(
        &self,
        session_id: u64,
        items: &[LockInItem],
        now_ms: i64,
    ) -> Result<LockInRecord, MistakesError> {
        let created = self.run("save", |connection| {
            let transaction = connection.transaction()?;
            transaction.execute(
                "INSERT OR IGNORE INTO lock_ins (session_id, items_json, created_at)
                 VALUES (?1, ?2, ?3)",
                params![sql_id(session_id), json(&items)?, now_ms],
            )?;
            let record = read_lock_in(&transaction, "session_id", sql_id(session_id))?;
            transaction.commit()?;
            Ok(record)
        })?;
        created.ok_or(MistakesError::NothingToPractice)
    }

    fn record_attempt(
        &self,
        attempt: &NewLockInAttempt,
        finish: Option<&LockInFinish>,
    ) -> Result<(), MistakesError> {
        self.run("save", |connection| {
            let transaction = connection.transaction()?;
            transaction.execute(
                "INSERT INTO lock_in_attempts (lock_in_id, round, mistake_id, try_number, input,
                                               answer, passed, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    sql_id(attempt.lock_in_id),
                    i64::from(attempt.round),
                    sql_id(attempt.mistake_id),
                    i64::from(attempt.try_number),
                    attempt.input.map_or(SHOWN, InputKind::as_str),
                    attempt.answer,
                    i64::from(attempt.passed),
                    attempt.created_at
                ],
            )?;
            if let Some(finish) = finish {
                transaction.execute(
                    "UPDATE lock_ins SET finished_at = ?2 WHERE id = ?1 AND finished_at IS NULL",
                    params![sql_id(attempt.lock_in_id), finish.finished_at],
                )?;
                for ladder_move in &finish.moves {
                    transaction.execute(
                        "UPDATE mistakes SET ladder_step = MAX(ladder_step, ?2), next_review_at = ?3
                         WHERE id = ?1 AND fixed_at IS NULL",
                        params![
                            sql_id(ladder_move.mistake_id),
                            i64::from(ladder_move.ladder_step),
                            ladder_move.next_review_at
                        ],
                    )?;
                }
            }
            transaction.commit()
        })
    }

    fn ladder_progress(&self, mistake_id: u64) -> Result<Option<Progress>, MistakesError> {
        self.run("read", |connection| read_progress(connection, mistake_id))
    }

    fn local_offset_ms(&self, at_ms: i64) -> Result<i64, MistakesError> {
        self.run("read", |connection| local_offset_ms(connection, at_ms))
    }

    fn self_fix(
        &self,
        session_id: u64,
        sequence: i64,
    ) -> Result<Option<StoredSelfFix>, MistakesError> {
        self.run("read", |connection| {
            connection
                .query_row(
                    "SELECT mistake_id, input, answer, passed, new_step
                     FROM debrief_self_fixes WHERE session_id = ?1 AND sequence = ?2",
                    params![sql_id(session_id), sequence],
                    |row| {
                        Ok(StoredSelfFix {
                            mistake_id: to_id(row.get(0)?),
                            input: InputKind::parse(&row.get::<_, String>(1)?),
                            answer: row.get(2)?,
                            passed: row.get::<_, i64>(3)? != 0,
                            new_step: row
                                .get::<_, Option<i64>>(4)?
                                .and_then(|step| u8::try_from(step).ok()),
                        })
                    },
                )
                .optional()
        })
    }

    fn save_self_fix(
        &self,
        fix: &NewSelfFix,
        update: Option<ScheduleUpdate>,
    ) -> Result<bool, MistakesError> {
        self.run("save", |connection| {
            let transaction = connection.transaction()?;
            let inserted = transaction.execute(
                "INSERT OR IGNORE INTO debrief_self_fixes
                    (session_id, sequence, mistake_id, input, answer, passed, new_step, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    sql_id(fix.session_id),
                    fix.sequence,
                    sql_id(fix.mistake_id),
                    fix.input.map_or(SHOWN, InputKind::as_str),
                    fix.answer,
                    i64::from(fix.passed),
                    fix.new_step.map(i64::from),
                    fix.created_at
                ],
            )? > 0;
            if let (true, Some(update)) = (inserted, update) {
                apply(&transaction, fix.mistake_id, &update)?;
            }
            transaction.commit()?;
            Ok(inserted)
        })
    }
}
