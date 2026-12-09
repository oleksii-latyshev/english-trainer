use crate::conversation::SessionStore;
use crate::learning::infra::sqlite::independent_sessions_by_phrase;
use crate::learning::session_stats::count_words;
use crate::progress::{
    domain::{
        is_valid_target, ConnectorTargetRow, CorrectUse, CorrectUseSource, CrutchTargetRow,
        MistakeEvent, OwnUse, ProgressData, ProgressSession, TimedAnswer, DEFAULT_PACE_TARGET,
        WEEKS,
    },
    error::ProgressError,
    ports::ProgressStore,
};
use rusqlite::{Connection, OptionalExtension};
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

    fn save_pace_target(&self, words_per_minute: u32) -> Result<(), ProgressError> {
        self.sessions
            .with_connection(|connection| write_pace_target(connection, words_per_minute))
            .map_err(|source| ProgressError::Storage {
                operation: "save the pace target for",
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

fn read_sessions(
    connection: &Connection,
    now_ms: i64,
) -> rusqlite::Result<Vec<(ProgressSession, bool)>> {
    let (now_monday, started_monday) = (monday_of("?1"), monday_of("started_at"));
    let sql = format!(
        "SELECT id,
                date(started_at / 1000, 'unixepoch', 'localtime'),
                CAST(ROUND((julianday({now_monday}) - julianday({started_monday})) / 7.0) AS INTEGER),
                COALESCE(active_duration_ms, 0),
                COALESCE(practice_mode, 'voice') = 'text_chat',
                mode = 'retelling'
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
                row.get::<_, bool>(5)?,
            ))
        },
    )?;
    let mut sessions = Vec::new();
    let mut is_paced = Vec::new();
    for row in rows {
        let (id, started_on, weeks_ago, active_ms, is_text_chat, is_retelling) = row?;
        if let Ok(weeks_ago) = usize::try_from(weeks_ago).map(|weeks_ago| weeks_ago.min(WEEKS)) {
            sessions.push(ProgressSession {
                id,
                weeks_ago,
                started_on,
                active_ms,
                is_text_chat,
                answers: Vec::new(),
                timed_answers: Vec::new(),
            });
            is_paced.push(!is_retelling);
        }
    }
    Ok(sessions.into_iter().zip(is_paced).collect())
}

fn add_answers(
    connection: &Connection,
    sessions: &mut [(ProgressSession, bool)],
) -> rusqlite::Result<()> {
    let index_of: HashMap<u64, usize> = sessions
        .iter()
        .enumerate()
        .map(|(index, (session, _))| (session.id, index))
        .collect();
    let mut statement = connection.prepare(
        "SELECT session_id, user_transcript, answer_duration_ms FROM turns ORDER BY session_id, sequence",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((
            u64::try_from(row.get::<_, i64>(0)?).unwrap_or(0),
            row.get::<_, String>(1)?,
            row.get::<_, Option<i64>>(2)?
                .and_then(|duration_ms| u64::try_from(duration_ms).ok()),
        ))
    })?;
    for row in rows {
        let (session_id, transcript, duration_ms) = row?;
        let Some(&index) = index_of.get(&session_id) else {
            continue;
        };
        let (session, is_paced) = &mut sessions[index];
        if let (true, Some(duration_ms)) = (*is_paced, duration_ms) {
            session.timed_answers.push(TimedAnswer {
                words: count_words(&transcript),
                duration_ms,
            });
        }
        session.answers.push(transcript);
    }
    Ok(())
}

fn read_pace_target(connection: &Connection) -> rusqlite::Result<u32> {
    let stored: Option<i64> = connection
        .query_row(
            "SELECT words_per_minute FROM pace_target WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    Ok(stored
        .and_then(|value| u32::try_from(value).ok())
        .filter(|&value| is_valid_target(value))
        .unwrap_or(DEFAULT_PACE_TARGET))
}

fn write_pace_target(connection: &Connection, words_per_minute: u32) -> rusqlite::Result<()> {
    connection.execute(
        "INSERT INTO pace_target (id, words_per_minute) VALUES (1, ?1)
         ON CONFLICT(id) DO UPDATE SET words_per_minute = excluded.words_per_minute",
        [words_per_minute],
    )?;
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

fn read_steered_clean_answers(connection: &Connection) -> rusqlite::Result<Vec<CorrectUse>> {
    let mut statement = connection.prepare(
        "SELECT m.rule_key, date(s.started_at / 1000, 'unixepoch', 'localtime'), t.user_transcript
         FROM turn_steering st
         JOIN mistakes m ON m.id = st.item_id
         JOIN turns t ON t.session_id = st.session_id AND t.sequence = st.sequence + 1
         JOIN turn_feedback f ON f.session_id = t.session_id AND f.sequence = t.sequence
         JOIN sessions s ON s.id = t.session_id
         WHERE st.item_type = 'rule' AND m.rule_key IS NOT NULL
           AND s.ended_at IS NOT NULL AND s.is_mistake_practice = 0
           AND NOT EXISTS (
               SELECT 1 FROM mistake_occurrences o JOIN mistakes found ON found.id = o.mistake_id
               WHERE o.session_id = t.session_id AND o.sequence = t.sequence
                 AND found.rule_key = m.rule_key)
         ORDER BY t.session_id, t.sequence",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(CorrectUse {
            rule_key: row.get(0)?,
            source: CorrectUseSource::SteeredAnswer,
            date: row.get(1)?,
            text: row.get(2)?,
        })
    })?;
    rows.collect()
}

fn read_passed_practice_attempts(connection: &Connection) -> rusqlite::Result<Vec<CorrectUse>> {
    let mut statement = connection.prepare(
        "SELECT r.rule_key, date(a.created_at / 1000, 'unixepoch', 'localtime'), a.answer
         FROM mistake_attempts a JOIN mistake_runs r ON r.id = a.run_id
         WHERE r.kind = 'rule' AND r.rule_key IS NOT NULL
           AND a.input = 'spoken' AND a.outcome = 'pass' AND a.step IN (3, 4)
         ORDER BY a.created_at, a.id",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(CorrectUse {
            rule_key: row.get(0)?,
            source: CorrectUseSource::PracticeAttempt,
            date: row.get(1)?,
            text: row.get(2)?,
        })
    })?;
    rows.collect()
}

fn read_correct_uses(connection: &Connection) -> rusqlite::Result<Vec<CorrectUse>> {
    let mut uses = read_steered_clean_answers(connection)?;
    uses.extend(read_passed_practice_attempts(connection)?);
    Ok(uses)
}

fn read_crutches(connection: &Connection) -> rusqlite::Result<Vec<CrutchTargetRow>> {
    let mut statement = connection.prepare(
        "SELECT t.phrase, COALESCE(v.replacements, '[]'), t.from_session_id,
                CASE WHEN t.done_at IS NULL THEN NULL
                     ELSE date(t.done_at / 1000, 'unixepoch', 'localtime') END
         FROM crutch_targets t LEFT JOIN crutch_verdicts v ON v.phrase = t.phrase
         ORDER BY t.id",
    )?;
    let rows = statement.query_map([], |row| {
        let replacements: Vec<String> =
            serde_json::from_str(&row.get::<_, String>(1)?).unwrap_or_default();
        Ok(CrutchTargetRow {
            phrase: row.get(0)?,
            replacement: replacements.into_iter().next().unwrap_or_default(),
            from_session_id: u64::try_from(row.get::<_, i64>(2)?).unwrap_or(0),
            done_on: row.get(3)?,
        })
    })?;
    rows.collect()
}

fn read_connectors(connection: &Connection) -> rusqlite::Result<Vec<ConnectorTargetRow>> {
    let mut statement = connection.prepare(
        "SELECT word, from_session_id,
                CASE WHEN done_at IS NULL THEN NULL
                     ELSE date(done_at / 1000, 'unixepoch', 'localtime') END
         FROM connector_targets ORDER BY id",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(ConnectorTargetRow {
            word: row.get(0)?,
            from_session_id: u64::try_from(row.get::<_, i64>(1)?).unwrap_or(0),
            done_on: row.get(2)?,
        })
    })?;
    rows.collect()
}

fn read_progress(connection: &Connection, now_ms: i64) -> rusqlite::Result<ProgressData> {
    let mut sessions = read_sessions(connection, now_ms)?;
    sessions.retain(|(session, _)| session.weeks_ago < WEEKS);
    add_answers(connection, &mut sessions)?;
    Ok(ProgressData {
        week_starts: week_starts(connection, now_ms)?,
        sessions: sessions.into_iter().map(|(session, _)| session).collect(),
        mistakes: read_mistakes(connection)?,
        own_uses: read_own_uses(connection)?,
        correct_uses: read_correct_uses(connection)?,
        pace_target: read_pace_target(connection)?,
        crutches: read_crutches(connection)?,
        connectors: read_connectors(connection)?,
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
    fn spoken_durations_become_timed_answers_except_in_retelling() {
        let mut database = SessionDatabase::open_in_memory().unwrap();
        let connection = database.connection_mut();
        let talk = insert_session(connection, NOW, "voice", false);
        let retell = insert_session(connection, NOW, "voice", false);
        connection
            .execute(
                "UPDATE sessions SET mode = 'retelling' WHERE id = ?1",
                [retell],
            )
            .unwrap();
        insert_turn(connection, talk, 1, "one two three");
        insert_turn(connection, talk, 2, "typed, no duration");
        insert_turn(connection, retell, 1, "a long story");
        connection
            .execute(
                "UPDATE turns SET answer_duration_ms = 6000 WHERE sequence = 1",
                [],
            )
            .unwrap();

        let data = read_progress(connection, NOW).unwrap();

        assert_eq!(
            data.sessions[0].timed_answers,
            [TimedAnswer {
                words: 3,
                duration_ms: 6000
            }]
        );
        assert_eq!(data.sessions[0].answers.len(), 2);
        assert!(data.sessions[1].timed_answers.is_empty());
        assert_eq!(data.sessions[1].answers, ["a long story"]);
    }

    #[test]
    fn the_pace_target_defaults_to_one_hundred_twenty_and_keeps_the_saved_value() {
        let mut database = SessionDatabase::open_in_memory().unwrap();
        let connection = database.connection_mut();

        assert_eq!(read_pace_target(connection).unwrap(), DEFAULT_PACE_TARGET);
        write_pace_target(connection, 100).unwrap();
        write_pace_target(connection, 140).unwrap();

        assert_eq!(read_progress(connection, NOW).unwrap().pace_target, 140);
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

    fn insert_rule_mistake(connection: &Connection, key: &str, rule: &str) -> i64 {
        connection
            .execute(
                "INSERT INTO mistakes (normalized_key, category, original_example, corrected_example, explanation, last_seen_at, next_review_at, rule_key)
                 VALUES (?1, 'grammar', 'said', 'natural', 'why', 0, 0, ?2)",
                rusqlite::params![key, rule],
            )
            .unwrap();
        connection.last_insert_rowid()
    }

    fn steer(connection: &Connection, session: i64, sequence: i64, mistake: i64) {
        connection
            .execute(
                "INSERT INTO turn_steering (session_id, sequence, item_type, item_id) VALUES (?1, ?2, 'rule', ?3)",
                rusqlite::params![session, sequence, mistake],
            )
            .unwrap();
    }

    fn coach(connection: &Connection, session: i64, sequence: i64) {
        connection
            .execute(
                "INSERT INTO turn_feedback (session_id, sequence, feedback_json) VALUES (?1, ?2, '{}')",
                rusqlite::params![session, sequence],
            )
            .unwrap();
    }

    fn found(connection: &Connection, mistake: i64, session: i64, sequence: i64) {
        connection
            .execute(
                "INSERT INTO mistake_occurrences (mistake_id, session_id, sequence, created_at) VALUES (?1, ?2, ?3, 0)",
                rusqlite::params![mistake, session, sequence],
            )
            .unwrap();
    }

    #[test]
    fn only_coached_steered_answers_without_a_mistake_of_that_rule_count_as_correct() {
        let mut database = SessionDatabase::open_in_memory().unwrap();
        let connection = database.connection_mut();
        let session = insert_session(connection, NOW, "voice", false);
        for sequence in 1..=7 {
            insert_turn(connection, session, sequence, &format!("answer {sequence}"));
        }
        let articles = insert_rule_mistake(connection, "a", "articles");
        let prepositions = insert_rule_mistake(connection, "p", "prepositions");
        steer(connection, session, 1, articles);
        coach(connection, session, 2);
        steer(connection, session, 2, articles);
        coach(connection, session, 3);
        found(connection, articles, session, 3);
        steer(connection, session, 3, articles);
        coach(connection, session, 4);
        found(connection, prepositions, session, 4);
        steer(connection, session, 4, articles);
        steer(connection, session, 5, articles);
        coach(connection, session, 6);

        let uses = read_steered_clean_answers(connection).unwrap();

        let answers: Vec<&str> = uses.iter().map(|used| used.text.as_str()).collect();
        assert_eq!(answers, ["answer 2", "answer 4", "answer 6"]);
        assert!(uses.iter().all(|used| used.rule_key == "articles"));
        assert_eq!(uses[0].date, "2026-10-08");
    }

    #[test]
    fn only_passed_spoken_attempts_on_writing_steps_of_a_rule_run_count_as_correct() {
        let mut database = SessionDatabase::open_in_memory().unwrap();
        let connection = database.connection_mut();
        connection
            .execute_batch(
                "INSERT INTO mistake_runs (kind, rule_key, items_json, created_at) VALUES ('rule', 'articles', '[]', 0);
                 INSERT INTO mistake_runs (kind, rule_key, items_json, created_at) VALUES ('due', NULL, '[]', 0);",
            )
            .unwrap();
        let attempts = [
            (1, 3, "spoken", "pass", "I bought a car."),
            (1, 3, "typed", "pass", "typed"),
            (1, 3, "spoken", "miss", "missed"),
            (1, 2, "spoken", "pass", "a choice"),
            (2, 3, "spoken", "pass", "other run"),
        ];
        for (index, (run, step, input, outcome, answer)) in attempts.into_iter().enumerate() {
            let mistake = insert_rule_mistake(connection, &format!("m{index}"), "articles");
            connection
                .execute(
                    "INSERT INTO mistake_attempts (mistake_id, run_id, step, input, answer, outcome, checked_by, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'local', ?7)",
                    rusqlite::params![mistake, run, step, input, answer, outcome, 1_000 * (index as i64 + 1)],
                )
                .unwrap();
        }

        let uses = read_passed_practice_attempts(connection).unwrap();

        assert_eq!(uses.len(), 1);
        assert_eq!(uses[0].text, "I bought a car.");
        assert_eq!(uses[0].rule_key, "articles");
    }

    #[test]
    fn crutch_targets_come_back_with_their_first_replacement_and_done_date() {
        let mut database = SessionDatabase::open_in_memory().unwrap();
        let connection = database.connection_mut();
        connection
            .execute(
                "INSERT INTO crutch_verdicts (phrase, is_crutch, why, situation, replacements, judged_at)
                 VALUES ('a little bit', 1, 'w', 's', '[\"slightly\", \"somewhat\"]', 1)",
                [],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO crutch_targets (phrase, from_session_id, started_at, done_session_id, done_at)
                 VALUES ('a little bit', 3, 1, 9, ?1), ('no verdict yet', 9, 2, NULL, NULL)",
                [NOW],
            )
            .unwrap();

        let rows = read_crutches(connection).unwrap();

        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].phrase, "a little bit");
        assert_eq!(rows[0].replacement, "slightly");
        assert_eq!(rows[0].from_session_id, 3);
        assert_eq!(rows[0].done_on.as_deref(), Some("2026-10-08"));
        assert_eq!(rows[1].replacement, "");
        assert_eq!(rows[1].done_on, None);
    }

    #[test]
    fn connector_targets_come_back_with_their_done_date() {
        let mut database = SessionDatabase::open_in_memory().unwrap();
        let connection = database.connection_mut();
        connection
            .execute(
                "INSERT INTO connector_targets (word, from_session_id, started_at, done_session_id, done_at)
                 VALUES ('however', 3, 1, 9, ?1), ('instead', 9, 2, NULL, NULL)",
                [NOW],
            )
            .unwrap();

        let rows = read_connectors(connection).unwrap();

        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].word, "however");
        assert_eq!(rows[0].from_session_id, 3);
        assert_eq!(rows[0].done_on.as_deref(), Some("2026-10-08"));
        assert_eq!(rows[1].done_on, None);
    }
}
