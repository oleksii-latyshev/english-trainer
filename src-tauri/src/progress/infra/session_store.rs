use crate::conversation::SessionStore;
use crate::learning::infra::sqlite::independent_sessions_by_phrase;
use crate::progress::{
    domain::{MistakeEvent, OwnUse, ProgressData, ProgressSession, WEEKS},
    error::ProgressError,
    ports::ProgressStore,
};
use rusqlite::Connection;
use std::collections::HashMap;

const MS_PER_WEEK: i64 = 7 * 86_400_000;

fn monday_of(milliseconds: &str) -> String {
    format!("date({milliseconds} / 1000, 'unixepoch', 'localtime', '-6 days', 'weekday 1')")
}

pub struct SessionProgressStore {
    sessions: SessionStore,
}

impl SessionProgressStore {
    pub fn new(sessions: SessionStore) -> Self {
        Self { sessions }
    }
}

impl ProgressStore for SessionProgressStore {
    fn read(&self, now_ms: i64) -> Result<ProgressData, ProgressError> {
        self.sessions
            .with_connection(|connection| read_progress(connection, now_ms))
            .map_err(|source| ProgressError::Storage {
                operation: "read",
                source: Box::new(source),
            })
    }
}

fn week_starts(connection: &Connection, now_ms: i64) -> rusqlite::Result<Vec<String>> {
    let sql = "SELECT date(?1 / 1000, 'unixepoch', 'localtime', '-6 days', 'weekday 1', '-' || (?2 * 7) || ' days')";
    (0..WEEKS)
        .rev()
        .map(|weeks_ago| {
            connection.query_row(sql, rusqlite::params![now_ms, weeks_ago as i64], |row| {
                row.get(0)
            })
        })
        .collect()
}

fn read_sessions(connection: &Connection, now_ms: i64) -> rusqlite::Result<Vec<ProgressSession>> {
    let (now_monday, started_monday) = (monday_of("?1"), monday_of("started_at"));
    let sql = format!(
        "SELECT id,
                date(started_at / 1000, 'unixepoch', 'localtime'),
                CAST(ROUND((julianday({now_monday}) - julianday({started_monday})) / 7.0) AS INTEGER),
                COALESCE(active_duration_ms, 0),
                COALESCE(practice_mode, 'voice') = 'text_chat'
         FROM sessions
         WHERE ended_at IS NOT NULL AND is_mistake_practice = 0 AND started_at >= ?2
         ORDER BY id"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(
        rusqlite::params![now_ms, now_ms - (WEEKS as i64 + 1) * MS_PER_WEEK],
        |row| {
            Ok((
                u64::try_from(row.get::<_, i64>(0)?).unwrap_or(0),
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                u64::try_from(row.get::<_, i64>(3)?).unwrap_or(0),
                row.get::<_, bool>(4)?,
            ))
        },
    )?;
    let mut sessions = Vec::new();
    for row in rows {
        let (id, started_on, weeks_ago, active_ms, is_text_chat) = row?;
        if let Ok(weeks_ago) = usize::try_from(weeks_ago).map(|weeks_ago| weeks_ago.min(WEEKS)) {
            sessions.push(ProgressSession {
                id,
                weeks_ago,
                started_on,
                active_ms,
                is_text_chat,
                answers: Vec::new(),
            });
        }
    }
    Ok(sessions)
}

fn add_answers(connection: &Connection, sessions: &mut [ProgressSession]) -> rusqlite::Result<()> {
    let index_of: HashMap<u64, usize> = sessions
        .iter()
        .enumerate()
        .map(|(index, session)| (session.id, index))
        .collect();
    let mut statement = connection
        .prepare("SELECT session_id, user_transcript FROM turns ORDER BY session_id, sequence")?;
    let rows = statement.query_map([], |row| {
        Ok((
            u64::try_from(row.get::<_, i64>(0)?).unwrap_or(0),
            row.get::<_, String>(1)?,
        ))
    })?;
    for row in rows {
        let (session_id, transcript) = row?;
        if let Some(&index) = index_of.get(&session_id) {
            sessions[index].answers.push(transcript);
        }
    }
    Ok(())
}

fn read_mistakes(connection: &Connection) -> rusqlite::Result<Vec<MistakeEvent>> {
    let mut statement = connection.prepare(
        "SELECT o.session_id, o.sequence, m.rule_key, m.original_example, m.corrected_example
         FROM mistake_occurrences o JOIN mistakes m ON m.id = o.mistake_id
         WHERE m.rule_key IS NOT NULL
         ORDER BY o.session_id, o.sequence",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(MistakeEvent {
            session_id: u64::try_from(row.get::<_, i64>(0)?).unwrap_or(0),
            sequence: u32::try_from(row.get::<_, i64>(1)?).unwrap_or(0),
            rule_key: row.get(2)?,
            said: row.get(3)?,
            more_natural: row.get(4)?,
        })
    })?;
    rows.collect()
}

fn read_own_uses(connection: &Connection) -> rusqlite::Result<Vec<OwnUse>> {
    let mut statement = connection.prepare("SELECT id, phrase FROM phrase_cards")?;
    let phrases: HashMap<u64, String> = statement
        .query_map([], |row| {
            Ok((
                u64::try_from(row.get::<_, i64>(0)?).unwrap_or(0),
                row.get::<_, String>(1)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    let mut uses = Vec::new();
    for (phrase_id, session_ids) in independent_sessions_by_phrase(connection)? {
        let Some(phrase) = phrases.get(&phrase_id) else {
            continue;
        };
        uses.extend(session_ids.into_iter().map(|session_id| OwnUse {
            session_id,
            phrase: phrase.clone(),
        }));
    }
    Ok(uses)
}

fn read_progress(connection: &Connection, now_ms: i64) -> rusqlite::Result<ProgressData> {
    let mut sessions = read_sessions(connection, now_ms)?;
    sessions.retain(|session| session.weeks_ago < WEEKS);
    add_answers(connection, &mut sessions)?;
    Ok(ProgressData {
        week_starts: week_starts(connection, now_ms)?,
        sessions,
        mistakes: read_mistakes(connection)?,
        own_uses: read_own_uses(connection)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::SessionDatabase;

    const NOW: i64 = 1_791_460_800_000;
    const DAY_MS: i64 = 86_400_000;

    fn insert_session(connection: &Connection, started_at: i64, mode: &str, practice: bool) -> i64 {
        connection
            .execute(
                "INSERT INTO sessions (mode, scenario, started_at, ended_at, opening_question, active_duration_ms, practice_mode, is_mistake_practice)
                 VALUES ('conversation', 'free', ?1, ?1, 'Q?', 120000, ?2, ?3)",
                rusqlite::params![started_at, mode, practice],
            )
            .unwrap();
        connection.last_insert_rowid()
    }

    fn insert_turn(connection: &Connection, session: i64, sequence: i64, text: &str) {
        connection
            .execute(
                "INSERT INTO turns (session_id, sequence, user_transcript, assistant_reply, assistant_question, created_at)
                 VALUES (?1, ?2, ?3, 'R', 'Q?', 0)",
                rusqlite::params![session, sequence, text],
            )
            .unwrap();
    }

    #[test]
    fn weeks_start_on_monday_and_end_with_the_current_one() {
        let mut database = SessionDatabase::open_in_memory().unwrap();

        let starts = week_starts(database.connection_mut(), NOW).unwrap();

        assert_eq!(starts.len(), WEEKS);
        assert_eq!(starts[WEEKS - 1], "2026-10-05");
        assert_eq!(starts[WEEKS - 2], "2026-09-28");
        assert_eq!(starts[0], "2026-08-17");
    }

    #[test]
    fn sessions_land_in_their_week_and_drills_unfinished_and_old_ones_are_left_out() {
        let mut database = SessionDatabase::open_in_memory().unwrap();
        let connection = database.connection_mut();
        let this_week = insert_session(connection, NOW, "voice", false);
        let last_week = insert_session(connection, NOW - 7 * DAY_MS, "text_chat", false);
        insert_session(connection, NOW, "voice", true);
        insert_session(connection, NOW - 70 * DAY_MS, "voice", false);
        connection
            .execute(
                "UPDATE sessions SET ended_at = NULL WHERE id = ?1",
                [insert_session(connection, NOW - 2 * DAY_MS, "voice", false)],
            )
            .unwrap();
        insert_turn(connection, this_week, 1, "first answer");
        insert_turn(connection, this_week, 2, "second answer");
        insert_turn(connection, last_week, 1, "typed answer");

        let data = read_progress(connection, NOW).unwrap();

        let placed: Vec<(i64, usize, bool)> = data
            .sessions
            .iter()
            .map(|session| (session.id as i64, session.weeks_ago, session.is_text_chat))
            .collect();
        assert_eq!(placed, [(this_week, 0, false), (last_week, 1, true)]);
        assert_eq!(data.sessions[0].answers, ["first answer", "second answer"]);
        assert_eq!(data.sessions[0].started_on, "2026-10-08");
    }

    #[test]
    fn mistakes_with_a_rule_come_back_with_their_wording() {
        let mut database = SessionDatabase::open_in_memory().unwrap();
        let connection = database.connection_mut();
        let session = insert_session(connection, NOW, "voice", false);
        insert_turn(connection, session, 1, "I have went");
        connection
            .execute(
                "INSERT INTO mistakes (normalized_key, category, original_example, corrected_example, explanation, last_seen_at, next_review_at, rule_key)
                 VALUES ('k', 'grammar', 'I have went', 'I have gone', 'why', 0, 0, 'past_simple_vs_present_perfect')",
                [],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO mistake_occurrences (mistake_id, session_id, sequence, created_at) VALUES (1, ?1, 1, 0)",
                [session],
            )
            .unwrap();

        let mistakes = read_mistakes(connection).unwrap();

        assert_eq!(mistakes.len(), 1);
        assert_eq!(mistakes[0].said, "I have went");
        assert_eq!(mistakes[0].more_natural, "I have gone");
        assert_eq!(mistakes[0].rule_key, "past_simple_vs_present_perfect");
    }
}
