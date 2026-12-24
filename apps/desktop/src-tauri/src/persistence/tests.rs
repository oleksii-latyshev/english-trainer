use super::*;
use crate::providers::{FocusCategory, FocusFeedback};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_PATH: AtomicUsize = AtomicUsize::new(0);

fn test_database_path() -> std::path::PathBuf {
    let index = NEXT_PATH.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "english-trainer-db-{}-{index}.sqlite3",
        std::process::id()
    ))
}

fn sample_turn_feedback(category: FocusCategory, improved: &str) -> TurnFeedback {
    TurnFeedback {
        focus_feedback: vec![FocusFeedback {
            category,
            original: "Original text".into(),
            improved: improved.into(),
            explanation: "Explanation note".into(),
        }],
        b2_rewrite: "Stronger rewrite.".into(),
        ..Default::default()
    }
}

#[test]
fn creates_versioned_schema_and_enforces_one_active_session() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    drop(db);

    let mut db = SessionDatabase::open(&path).unwrap();
    let first = db.create_session("Opening?").unwrap();
    assert!(db.create_session("Second?").is_err());
    assert!(db.finish_session(first).unwrap());
    assert!(db.create_session("Next?").is_ok());
    drop(db);
    let _ = std::fs::remove_file(path);
}

#[test]
fn migrates_existing_version_two_database_to_current_version() {
    let path = test_database_path();
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection
        .execute_batch(
            "CREATE TABLE sessions (
            id INTEGER PRIMARY KEY AUTOINCREMENT, mode TEXT NOT NULL, scenario TEXT NOT NULL,
            started_at INTEGER NOT NULL, ended_at INTEGER, conversation_provider TEXT NOT NULL DEFAULT 'agy',
            opening_question TEXT NOT NULL
        );
        CREATE UNIQUE INDEX one_active_session ON sessions ((1)) WHERE ended_at IS NULL;
        CREATE TABLE turns (
            id INTEGER PRIMARY KEY AUTOINCREMENT, session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
            sequence INTEGER NOT NULL, user_transcript TEXT NOT NULL, assistant_reply TEXT NOT NULL,
            assistant_question TEXT NOT NULL, created_at INTEGER NOT NULL, UNIQUE(session_id, sequence)
        );
        CREATE TABLE turn_feedback (
            session_id INTEGER NOT NULL, sequence INTEGER NOT NULL, feedback_json TEXT NOT NULL,
            PRIMARY KEY(session_id, sequence),
            FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE CASCADE
        );
        CREATE TABLE attempt_comparisons (
            session_id INTEGER NOT NULL, sequence INTEGER NOT NULL, comparison_json TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            PRIMARY KEY(session_id, sequence),
            FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE CASCADE
        );
        INSERT INTO sessions (mode, scenario, started_at, opening_question) VALUES ('conversation', 'free', 1, 'Question?');
        INSERT INTO turns (session_id, sequence, user_transcript, assistant_reply, assistant_question, created_at)
        VALUES (1, 1, 'Original', 'Reply', 'Next?', 1);
        INSERT INTO attempt_comparisons (session_id, sequence, comparison_json, created_at)
        VALUES (1, 1, '{\"turn_sequence\":1,\"original_transcript\":\"Original\",\"retry_transcript\":\"Retry\",\"target\":\"Target\",\"target_evidence\":\"newly_observed_in_retry\",\"word_count_change\":0,\"hesitation\":\"None\"}', 1);
        PRAGMA user_version = 2;",
        )
        .unwrap();
    drop(connection);

    let db = SessionDatabase::open(&path).unwrap();
    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(db.turns(1).unwrap()[0].learner, "Original");
    let restored = db.active_session().unwrap().unwrap();
    assert_eq!(restored.practice_mode, "voice");
    assert_eq!(restored.practice_phase, "speaking");
    assert_eq!(restored.written_turn_count, 0);
    let comparisons = db.comparisons(1).unwrap();
    assert_eq!(comparisons.len(), 1);
    assert_eq!(comparisons[0].retry_transcript, "Retry");

    let card = db
        .save_phrase_card("I work there", "Work note", Some(1), Some(1))
        .unwrap();
    assert_eq!(card.phrase, "I work there");
    let memory = db.get_learning_memory().unwrap();
    assert_eq!(memory.phrase_cards.len(), 1);

    drop(db);
    let _ = std::fs::remove_file(path);
}

#[test]
fn migrates_version_eight_database_keeping_old_turns_without_an_origin() {
    let path = test_database_path();
    let mut db = SessionDatabase::open(&path).unwrap();
    let session = db.create_session("Question?").unwrap();
    db.save_turn(
        session,
        1,
        &StoredTurn {
            learner: "Original".into(),
            assistant_reply: "Reply".into(),
            assistant_question: "Next?".into(),
            answered_by: None,
        },
    )
    .unwrap();
    db.connection
        .execute_batch(
            "ALTER TABLE turns DROP COLUMN answered_by_provider;
            ALTER TABLE turns DROP COLUMN answered_by_model;
            ALTER TABLE turns DROP COLUMN answered_by_backup;
            PRAGMA user_version = 8;",
        )
        .unwrap();
    drop(db);
    let mut db = SessionDatabase::open(&path).unwrap();
    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(db.turns(1).unwrap()[0].answered_by, None);
    let answered_by = crate::providers::AnsweredBy::apple(true);
    db.save_turn(
        1,
        2,
        &StoredTurn {
            learner: "Next".into(),
            assistant_reply: "Fine.".into(),
            assistant_question: "Why?".into(),
            answered_by: Some(answered_by.clone()),
        },
    )
    .unwrap();
    assert_eq!(db.turns(1).unwrap()[1].answered_by, Some(answered_by));
    drop(db);
    let _ = std::fs::remove_file(path);
}

#[test]
fn migrates_a_real_version_four_database_to_current_version() {
    let file = test_database_path();
    let connection = rusqlite::Connection::open(&file).unwrap();
    connection.execute_batch(
        "CREATE TABLE sessions (id INTEGER PRIMARY KEY AUTOINCREMENT, mode TEXT NOT NULL, scenario TEXT NOT NULL, started_at INTEGER NOT NULL, ended_at INTEGER, conversation_provider TEXT NOT NULL DEFAULT 'agy', opening_question TEXT NOT NULL);
         CREATE TABLE turns (id INTEGER PRIMARY KEY AUTOINCREMENT, session_id INTEGER NOT NULL REFERENCES sessions(id), sequence INTEGER NOT NULL, user_transcript TEXT NOT NULL, assistant_reply TEXT NOT NULL, assistant_question TEXT NOT NULL, created_at INTEGER NOT NULL);
         CREATE TABLE turn_feedback (session_id INTEGER NOT NULL, sequence INTEGER NOT NULL, feedback_json TEXT NOT NULL, PRIMARY KEY(session_id, sequence));
         CREATE TABLE attempt_comparisons (session_id INTEGER NOT NULL, sequence INTEGER NOT NULL, comparison_json TEXT NOT NULL, created_at INTEGER NOT NULL, PRIMARY KEY(session_id, sequence));
         CREATE TABLE mistakes (id INTEGER PRIMARY KEY AUTOINCREMENT, normalized_key TEXT NOT NULL UNIQUE, category TEXT NOT NULL, original_example TEXT NOT NULL, corrected_example TEXT NOT NULL, explanation TEXT NOT NULL, severity TEXT, confidence REAL, times_seen INTEGER NOT NULL DEFAULT 1, times_correct_afterwards INTEGER NOT NULL DEFAULT 0, last_seen_at INTEGER NOT NULL, last_reviewed_at INTEGER, next_review_at INTEGER NOT NULL, interval_days INTEGER NOT NULL DEFAULT 1, ease_factor REAL NOT NULL DEFAULT 2.5, status TEXT NOT NULL DEFAULT 'new');
         CREATE TABLE phrase_cards (id INTEGER PRIMARY KEY AUTOINCREMENT, phrase TEXT NOT NULL, normalized_phrase TEXT NOT NULL UNIQUE, meaning_or_note TEXT NOT NULL, session_id INTEGER, sequence INTEGER, created_at INTEGER NOT NULL, last_reviewed_at INTEGER, next_review_at INTEGER NOT NULL, interval_days INTEGER NOT NULL DEFAULT 1, ease_factor REAL NOT NULL DEFAULT 2.5, status TEXT NOT NULL DEFAULT 'learning');
         CREATE TABLE review_events (id INTEGER PRIMARY KEY AUTOINCREMENT, item_type TEXT NOT NULL, item_id INTEGER NOT NULL, response TEXT NOT NULL, created_at INTEGER NOT NULL, mistake_id INTEGER, phrase_id INTEGER);
         CREATE TABLE session_phrase_recalls (session_id INTEGER NOT NULL, phrase_id INTEGER NOT NULL, transcript TEXT NOT NULL, wording_observed INTEGER NOT NULL, created_at INTEGER NOT NULL, PRIMARY KEY(session_id, phrase_id));
         INSERT INTO phrase_cards (phrase, normalized_phrase, meaning_or_note, created_at, next_review_at) VALUES ('keep', 'keep', 'continue', 1, 0);
         PRAGMA user_version = 4;",
    )
    .unwrap();
    drop(connection);
    let db = SessionDatabase::open(&file).unwrap();
    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, crate::persistence::SCHEMA_VERSION);
    let preserved: String = db
        .connection
        .query_row("SELECT phrase FROM phrase_cards", [], |row| row.get(0))
        .unwrap();
    assert_eq!(preserved, "keep");
    drop(db);
    let _ = std::fs::remove_file(file);
}

#[test]
fn migrates_existing_version_three_database_to_recall_storage() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    db.connection
        .execute_batch("DROP TABLE ai_settings; DROP TABLE memory_review_items; DROP TABLE memory_review_runs; DROP TABLE session_phrase_recalls; DROP TABLE learning_usage_counter_baselines; DROP TABLE session_cue_exposures; DROP TABLE learning_usage_events; DROP TABLE turn_usage_assessments; PRAGMA user_version = 3;")
        .unwrap();
    drop(db);
    let db = SessionDatabase::open(&path).unwrap();
    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    assert!(crate::learning::daily_plan(db.connection(), 1).is_ok());
    let session = db.active_session().unwrap();
    assert!(session.is_none());
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn phrase_save_rejects_empty_normalized_text_and_incomplete_provenance() {
    let db = SessionDatabase::open_in_memory().unwrap();
    assert!(db.save_phrase_card("... !!!", "", None, None).is_err());
    assert!(db
        .save_phrase_card("Useful phrase", "", Some(1), None)
        .is_err());
}

#[test]
fn saving_phrase_card_deduplicates_by_normalized_text() {
    let db = SessionDatabase::open_in_memory().unwrap();
    let card1 = db
        .save_phrase_card("The main trade-off was...", "Note 1", None, None)
        .unwrap();
    assert_eq!(card1.id, 1);

    let card2 = db
        .save_phrase_card("the main trade-off was", "Note 2", None, None)
        .unwrap();
    assert_eq!(card2.id, card1.id);
    assert_eq!(card2.normalized_phrase, card1.normalized_phrase);

    let memory = db.get_learning_memory().unwrap();
    assert_eq!(memory.phrase_cards.len(), 1);
}

#[test]
fn due_target_selection_excludes_future_archived_and_current_session_items() {
    let mut db = SessionDatabase::open_in_memory().unwrap();
    let first = db.create_session("Opening?").unwrap();
    db.save_turn(
        first,
        1,
        &StoredTurn {
            learner: "I work in there".into(),
            assistant_reply: "Reply".into(),
            assistant_question: "Next?".into(),
            answered_by: None,
        },
    )
    .unwrap();
    db.save_turn_feedback(
        first,
        1,
        &sample_turn_feedback(FocusCategory::Grammar, "I work there"),
    )
    .unwrap();
    db.save_turn(
        first,
        2,
        &StoredTurn {
            learner: "I worked in there yesterday".into(),
            assistant_reply: "Reply".into(),
            assistant_question: "Another?".into(),
            answered_by: None,
        },
    )
    .unwrap();
    db.save_turn_feedback(
        first,
        2,
        &sample_turn_feedback(FocusCategory::Grammar, "I work there"),
    )
    .unwrap();
    db.save_phrase_card(
        "The main trade-off was",
        "Decision cue",
        Some(first),
        Some(1),
    )
    .unwrap();
    db.save_phrase_card("Future phrase", "Later", Some(first), Some(1))
        .unwrap();
    db.save_phrase_card("Archived phrase", "Old", Some(first), Some(1))
        .unwrap();
    db.finish_session(first).unwrap();
    let second = db.create_session("Opening?").unwrap();
    db.save_turn(
        second,
        1,
        &StoredTurn {
            learner: "Current answer".into(),
            assistant_reply: "Reply".into(),
            assistant_question: "Next?".into(),
            answered_by: None,
        },
    )
    .unwrap();
    db.save_phrase_card("Current phrase", "Current", Some(second), Some(1))
        .unwrap();
    db.connection
        .execute("UPDATE mistakes SET next_review_at = 0", [])
        .unwrap();
    db.connection
        .execute(
            "UPDATE phrase_cards SET next_review_at = 0 WHERE phrase != 'Future phrase'",
            [],
        )
        .unwrap();
    db.connection
        .execute(
            "UPDATE phrase_cards SET status = 'archived' WHERE phrase = 'Archived phrase'",
            [],
        )
        .unwrap();

    let phrase = db
        .next_learning_target(second, &[], false)
        .unwrap()
        .unwrap();
    assert_eq!(phrase.prompt.kind, "phrase");
    assert_eq!(phrase.prompt.target, "The main trade-off was");

    let mistake = db
        .next_learning_target(second, &[phrase.key], false)
        .unwrap()
        .unwrap();
    assert_eq!(mistake.prompt.kind, "mistake");
    assert_eq!(mistake.prompt.target, "I work there");
    assert!(db
        .next_learning_target(second, &[phrase.key, mistake.key], false)
        .unwrap()
        .is_none());

    db.connection
        .execute(
            "UPDATE phrase_cards SET meaning_or_note = ?1 WHERE phrase = 'The main trade-off was'",
            ["word ".repeat(50)],
        )
        .unwrap();
    let bounded = db
        .next_learning_target(second, &[], false)
        .unwrap()
        .unwrap();
    assert_eq!(bounded.prompt.cue.chars().count(), 160);
}

#[test]
fn session_mode_persists_and_turn_can_be_updated_in_place() {
    let mut db = SessionDatabase::open_in_memory().unwrap();
    let session_id = db
        .create_session_with_mode("coach", "What did you build?")
        .unwrap();
    let active = db.active_session().unwrap().unwrap();
    assert_eq!(active.id, session_id);
    let mode: String = db
        .connection
        .query_row(
            "SELECT mode FROM sessions WHERE id = ?1",
            [session_id as i64],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(mode, "coach");
    assert_eq!(active.opening_question, "What did you build?");

    let initial_turn = StoredTurn {
        learner: "I built a service.".into(),
        assistant_reply: "".into(),
        assistant_question: "".into(),
        answered_by: None,
    };
    db.save_turn(session_id, 1, &initial_turn).unwrap();
    let loaded = db.turn(session_id, 1).unwrap().unwrap();
    assert_eq!(loaded.learner, "I built a service.");
    assert_eq!(loaded.assistant_reply, "");

    let updated = db
        .update_turn(
            session_id,
            1,
            "Sounds interesting.",
            "What architecture did you use?",
            None,
            None,
        )
        .unwrap();
    assert!(updated);
    let after_update = db.turn(session_id, 1).unwrap().unwrap();
    assert_eq!(after_update.learner, "I built a service.");
    assert_eq!(after_update.assistant_reply, "Sounds interesting.");
    assert_eq!(
        after_update.assistant_question,
        "What architecture did you use?"
    );
}

fn stored(learner: &str) -> StoredTurn {
    StoredTurn {
        learner: learner.into(),
        assistant_reply: "Thanks".into(),
        assistant_question: "Next?".into(),
        answered_by: None,
    }
}

#[test]
fn version_nine_database_migrates_keeping_turns_without_details() {
    let mut db = SessionDatabase::open_in_memory().unwrap();
    let session_id = db.create_session("Opening?").unwrap();
    db.save_turn(session_id, 1, &stored("Old answer")).unwrap();
    db.connection
        .execute_batch(
            "DROP TABLE answer_help_uses;
             ALTER TABLE turns DROP COLUMN reply_ms;
             ALTER TABLE turns DROP COLUMN answer_duration_ms;
             PRAGMA user_version = 9;",
        )
        .unwrap();
    migrate(&db.connection).unwrap();
    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(
        db.turn(session_id, 1).unwrap().unwrap().learner,
        "Old answer"
    );
    assert_eq!(
        db.turn_details(session_id).unwrap(),
        vec![TurnDetails::default()]
    );
}

#[test]
fn turn_details_round_trip_per_turn() {
    let mut db = SessionDatabase::open_in_memory().unwrap();
    let session_id = db.create_session("Opening?").unwrap();
    db.record_answer_help_used(session_id, 1).unwrap();
    db.record_answer_help_used(session_id, 1).unwrap();
    db.save_turn_with_details(
        session_id,
        1,
        &stored("Spoken"),
        "voice",
        Some(800),
        Some(14_000),
    )
    .unwrap();
    db.save_turn_with_details(session_id, 2, &stored("Typed"), "text", None, None)
        .unwrap();
    assert!(db
        .update_turn(session_id, 2, "Reply", "Q?", None, Some(1_100))
        .unwrap());
    assert_eq!(
        db.turn_details(session_id).unwrap(),
        vec![
            TurnDetails {
                reply_ms: Some(800),
                answer_duration_ms: Some(14_000),
                help_used: true
            },
            TurnDetails {
                reply_ms: Some(1_100),
                answer_duration_ms: None,
                help_used: false
            },
        ]
    );
}

#[test]
fn stored_sessions_keep_their_goal_and_a_missing_goal_means_no_limit() {
    let path = test_database_path();
    let mut db = SessionDatabase::open(&path).unwrap();
    let with_goal = db.create_session("With goal?").unwrap();
    assert!(db.finish_session(with_goal).unwrap());
    let without_goal = db.create_session("No limit?").unwrap();
    db.connection
        .execute(
            "UPDATE sessions SET duration_goal_seconds = NULL WHERE id = ?1",
            [i64::try_from(without_goal).unwrap()],
        )
        .unwrap();
    assert_eq!(
        db.session_metadata(with_goal)
            .unwrap()
            .unwrap()
            .duration_goal_seconds,
        Some(600)
    );
    assert_eq!(
        db.session_metadata(without_goal)
            .unwrap()
            .unwrap()
            .duration_goal_seconds,
        None
    );
    assert_eq!(
        db.active_session().unwrap().unwrap().duration_goal_seconds,
        None
    );
    drop(db);
    let _ = std::fs::remove_file(path);
}

#[test]
fn the_profile_name_survives_a_save_and_old_profiles_get_an_empty_name() {
    let path = test_database_path();
    let mut db = SessionDatabase::open(&path).unwrap();
    assert_eq!(db.get_personal_profile().unwrap().name, "");
    db.save_personal_profile(&crate::personal_profile::PersonalProfile {
        name: "Oleksii".into(),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(db.get_personal_profile().unwrap().name, "Oleksii");
    drop(db);
    let _ = std::fs::remove_file(path);
}

fn mistake_columns(db: &SessionDatabase) -> Vec<String> {
    db.connection
        .prepare("PRAGMA table_info(mistakes)")
        .unwrap()
        .query_map([], |row| row.get::<_, String>(1))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn migrates_a_version_twenty_two_database_to_the_mistakes_lessons_schema() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    db.connection
        .execute_batch(
            "DROP INDEX idx_mistakes_rule_key;
             DROP TABLE mistake_lessons; DROP TABLE rule_cards; DROP TABLE rule_relapses;
             ALTER TABLE mistakes DROP COLUMN rule_key;
             ALTER TABLE mistakes DROP COLUMN ladder_step;
             ALTER TABLE mistakes DROP COLUMN fixed_at;
             ALTER TABLE mistakes DROP COLUMN step4_pass_days;
             INSERT INTO mistakes (normalized_key, category, original_example, corrected_example, explanation, times_seen, last_seen_at, next_review_at)
             VALUES ('grammar:i have a job', 'grammar', 'I have job', 'I have a job', 'Add a.', 1, 5, 6);
             PRAGMA user_version = 22;",
        )
        .unwrap();
    assert!(!mistake_columns(&db).contains(&"rule_key".to_string()));
    drop(db);

    let db = SessionDatabase::open(&path).unwrap();
    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    let columns = mistake_columns(&db);
    for column in ["rule_key", "ladder_step", "fixed_at", "step4_pass_days"] {
        assert!(columns.contains(&column.to_string()), "{column}");
    }
    let (rule, step, fixed, pass_days, said): (Option<String>, i64, Option<i64>, i64, String) = db
        .connection
        .query_row(
            "SELECT rule_key, ladder_step, fixed_at, step4_pass_days, original_example FROM mistakes",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
        )
        .unwrap();
    assert_eq!((rule, step, fixed, pass_days), (None, 1, None, 0));
    assert_eq!(said, "I have job");
    for table in ["mistake_lessons", "rule_cards", "rule_relapses"] {
        let count: i64 = db
            .connection
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(count, 0, "{table}");
    }
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn the_mistakes_migration_is_idempotent_when_columns_already_exist() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    db.connection
        .execute_batch("PRAGMA user_version = 22;")
        .unwrap();
    drop(db);
    let db = SessionDatabase::open(&path).unwrap();
    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn a_lesson_needs_a_valid_state_and_goes_away_with_its_mistake() {
    let db = SessionDatabase::open_in_memory().unwrap();
    db.connection
        .execute_batch(
            "INSERT INTO mistakes (id, normalized_key, category, original_example, corrected_example, explanation, last_seen_at, next_review_at)
             VALUES (1, 'k', 'grammar', 'a', 'b', 'c', 1, 1);",
        )
        .unwrap();
    assert!(db
        .connection
        .execute(
            "INSERT INTO mistake_lessons (mistake_id, state, updated_at) VALUES (1, 'weird', 1)",
            []
        )
        .is_err());
    db.connection
        .execute(
            "INSERT INTO mistake_lessons (mistake_id, state, updated_at) VALUES (1, 'pending', 1)",
            [],
        )
        .unwrap();
    db.connection.execute("PRAGMA foreign_keys = ON", []).ok();
    db.connection
        .execute("DELETE FROM mistakes WHERE id = 1", [])
        .unwrap();
    let left: i64 = db
        .connection
        .query_row("SELECT COUNT(*) FROM mistake_lessons", [], |row| row.get(0))
        .unwrap();
    assert_eq!(left, 0);
}

#[test]
fn migrates_a_version_twenty_three_database_to_the_practice_runs_schema() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    db.connection
        .execute_batch(
            "DROP TABLE mistake_attempts; DROP TABLE mistake_runs;
             INSERT INTO mistakes (id, normalized_key, category, original_example, corrected_example, explanation, last_seen_at, next_review_at)
             VALUES (1, 'grammar:i have a job', 'grammar', 'I have job', 'I have a job', 'Add a.', 5, 6);
             PRAGMA user_version = 23;",
        )
        .unwrap();
    drop(db);

    let db = SessionDatabase::open(&path).unwrap();
    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    db.connection
        .execute_batch(
            "INSERT INTO mistake_runs (id, kind, items_json, created_at) VALUES (1, 'due', '[]', 1);
             INSERT INTO mistake_attempts (mistake_id, run_id, step, input, answer, outcome, checked_by, created_at)
             VALUES (1, 1, 2, 'typed', 'x', 'checking', 'ai', 1);
             INSERT INTO mistake_attempts (mistake_id, run_id, step, input, answer, outcome, checked_by, created_at)
             VALUES (1, 1, 2, 'typed', 'y', 'retry', 'local', 2);",
        )
        .unwrap();
    assert!(db
        .connection
        .execute(
            "INSERT INTO mistake_attempts (mistake_id, run_id, step, input, answer, outcome, checked_by, created_at)
             VALUES (1, 1, 2, 'typed', 'z', 'pass', 'local', 3)",
            [],
        )
        .is_err());
    assert!(db
        .connection
        .execute(
            "INSERT INTO mistake_runs (kind, items_json, created_at) VALUES ('weird', '[]', 1)",
            [],
        )
        .is_err());
    let said: String = db
        .connection
        .query_row(
            "SELECT original_example FROM mistakes WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(said, "I have job");
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn migrates_a_version_twenty_five_database_putting_failed_lessons_back_to_pending() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    db.connection
        .execute_batch(
            "INSERT INTO mistakes (id, normalized_key, category, original_example, corrected_example, explanation, last_seen_at, next_review_at)
             VALUES (1, 'grammar:a', 'grammar', 'I has', 'I have', 'Use have.', 5, 6),
                    (2, 'grammar:b', 'grammar', 'He go', 'He goes', 'Add s.', 5, 6);
             INSERT INTO mistake_lessons (mistake_id, state, failures, updated_at) VALUES (1, 'failed', 2, 1);
             INSERT INTO mistake_lessons (mistake_id, state, explanation, failures, updated_at) VALUES (2, 'ready', 'Done.', 0, 1);
             PRAGMA user_version = 25;",
        )
        .unwrap();
    drop(db);

    let db = SessionDatabase::open(&path).unwrap();
    let lesson = |id: i64| -> (String, i64) {
        db.connection
            .query_row(
                "SELECT state, failures FROM mistake_lessons WHERE mistake_id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap()
    };
    assert_eq!(lesson(1), ("pending".to_string(), 0));
    assert_eq!(lesson(2), ("ready".to_string(), 0));
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn feedback_saved_before_the_debrief_reads_with_empty_new_lists_and_new_findings_round_trip() {
    let mut db = SessionDatabase::open_in_memory().unwrap();
    let session = db.create_session("Opening?").unwrap();
    for sequence in 1..=2 {
        db.save_turn(
            session,
            sequence,
            &StoredTurn {
                learner: "I go there".into(),
                assistant_reply: "Reply".into(),
                assistant_question: "Next?".into(),
                answered_by: None,
            },
        )
        .unwrap();
    }
    db.connection
        .execute(
            "INSERT INTO turn_feedback (session_id, sequence, feedback_json) VALUES (?1, 1, ?2)",
            params![
                to_sql_id(session).unwrap(),
                r#"{"focus_feedback":[{"category":"grammar","original":"I go","improved":"I went","explanation":"Past."}],"b2_rewrite":"I went there."}"#
            ],
        )
        .unwrap();

    let old = db.turn_feedback(session, 1).unwrap().unwrap();

    assert_eq!(old.focus_feedback.len(), 1);
    assert!(old.upgrades.is_empty() && old.gaps.is_empty() && old.words_to_take.is_empty());

    let new = TurnFeedback {
        upgrades: vec![crate::providers::Upgrade {
            original: "very tired".into(),
            improved: "exhausted".into(),
            explanation: "Stronger.".into(),
        }],
        gaps: vec![crate::providers::Gap {
            original: "the thing".into(),
            word: "agenda".into(),
            meaning: "a list of topics".into(),
        }],
        words_to_take: vec![crate::providers::WordToTake {
            phrase: "agenda".into(),
            meaning: "a list of topics".into(),
            example: "I wrote the agenda.".into(),
        }],
        ..sample_turn_feedback(FocusCategory::Vocabulary, "I went")
    };
    db.save_turn_feedback(session, 2, &new).unwrap();

    assert_eq!(db.turn_feedback(session, 2).unwrap(), Some(new));
}

#[test]
fn session_wins_are_taken_phrases_used_on_their_own() {
    let mut db = SessionDatabase::open_in_memory().unwrap();
    let first = db.create_session("Opening?").unwrap();
    for text in ["look into", "figure out", "come across"] {
        db.save_phrase_card(text, "note", None, None).unwrap();
    }
    db.finish_session(first).unwrap();
    let second = db.create_session("Opening?").unwrap();
    for sequence in 1..=2 {
        db.save_turn(
            second,
            sequence,
            &StoredTurn {
                learner: "Answer".into(),
                assistant_reply: "Reply".into(),
                assistant_question: "Next?".into(),
                answered_by: None,
            },
        )
        .unwrap();
    }
    let record = |item_id: i64, sequence: i64, outcome: &str| {
        db.connection
            .execute(
                "INSERT INTO learning_usage_events
                 (item_type, item_id, session_id, sequence, origin, original_turn_time, outcome, exact_excerpt, confidence, created_at)
                 VALUES ('phrase', ?1, ?2, ?3, 'assessment', 0, ?4, 'excerpt', 1.0, 0)",
                params![item_id, second as i64, sequence, outcome],
            )
            .unwrap();
    };
    record(1, 2, "correct");
    record(2, 1, "with_help");
    record(3, 1, "incorrect");
    record(1, 1, "correct");

    let wins = db.session_wins(second).unwrap();

    assert_eq!(
        wins.iter()
            .map(|win| (win.sequence, win.phrase.as_str()))
            .collect::<Vec<_>>(),
        [(1, "look into"), (2, "look into")]
    );
    assert!(db.session_wins(first).unwrap().is_empty());
}

#[test]
fn version_thirty_two_archives_mistakes_older_than_two_weeks_and_closes_open_runs() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let now_ms = i64::try_from(now_ms).unwrap();
    let old = now_ms - 20 * 86_400_000;
    let recent = now_ms - 86_400_000;
    db.connection
        .execute_batch(&format!(
            "INSERT INTO mistakes (id, normalized_key, category, original_example, corrected_example, explanation, last_seen_at, next_review_at)
             VALUES (1, 'old', 'grammar', 'a', 'b', 'c', {old}, 1),
                    (2, 'recent', 'grammar', 'a', 'b', 'c', {recent}, 1);
             INSERT INTO mistake_runs (kind, items_json, created_at) VALUES ('due', '[]', {old});
             PRAGMA user_version = 31;"
        ))
        .unwrap();
    drop(db);
    let db = SessionDatabase::open(&path).unwrap();
    let statuses: Vec<(i64, String)> = db
        .connection
        .prepare("SELECT id, status FROM mistakes ORDER BY id")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(statuses, [(1, "archived".into()), (2, "new".into())]);
    let open: i64 = db
        .connection
        .query_row(
            "SELECT COUNT(*) FROM mistake_runs WHERE finished_at IS NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(open, 0);
    drop(db);
    let _ = std::fs::remove_file(path);
}

#[test]
fn version_thirty_three_adds_the_lock_in_tables_to_a_version_thirty_two_database() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    db.connection
        .execute_batch(
            "DROP TABLE lock_in_attempts; DROP TABLE lock_ins; PRAGMA user_version = 32;",
        )
        .unwrap();
    drop(db);
    let db = SessionDatabase::open(&path).unwrap();
    let tables: i64 = db
        .connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name IN ('lock_ins', 'lock_in_attempts')",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(tables, 2);
    drop(db);
    let _ = std::fs::remove_file(path);
}

#[test]
fn version_thirty_eight_allows_the_fix_round_and_shown_answers_and_keeps_old_attempts() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    db.connection
        .execute_batch(
            "PRAGMA foreign_keys = OFF;
             DROP TABLE lock_in_attempts; DROP TABLE debrief_self_fixes;
             CREATE TABLE lock_in_attempts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                lock_in_id INTEGER NOT NULL REFERENCES lock_ins(id) ON DELETE CASCADE,
                round INTEGER NOT NULL CHECK(round BETWEEN 1 AND 4),
                mistake_id INTEGER NOT NULL REFERENCES mistakes(id) ON DELETE CASCADE,
                try_number INTEGER NOT NULL CHECK(try_number IN (1, 2)),
                input TEXT NOT NULL CHECK(input IN ('typed', 'spoken')),
                answer TEXT NOT NULL,
                passed INTEGER NOT NULL CHECK(passed IN (0, 1)),
                created_at INTEGER NOT NULL,
                UNIQUE(lock_in_id, round, mistake_id, try_number)
             );
             INSERT INTO lock_in_attempts (lock_in_id, round, mistake_id, try_number, input, answer, passed, created_at)
             VALUES (1, 1, 1, 1, 'typed', 'kept', 1, 5);
             PRAGMA user_version = 37;",
        )
        .unwrap();
    drop(db);
    let db = SessionDatabase::open(&path).unwrap();
    db.connection
        .execute_batch("PRAGMA foreign_keys = OFF;")
        .unwrap();
    let kept: String = db
        .connection
        .query_row(
            "SELECT answer FROM lock_in_attempts WHERE round = 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(kept, "kept");
    db.connection
        .execute(
            "INSERT INTO lock_in_attempts (lock_in_id, round, mistake_id, try_number, input, answer, passed, created_at)
             VALUES (1, 0, 1, 1, 'shown', '', 0, 6)",
            [],
        )
        .unwrap();
    db.connection
        .execute(
            "INSERT INTO debrief_self_fixes (session_id, sequence, mistake_id, input, answer, passed, created_at)
             VALUES (1, 1, 1, 'shown', '', 0, 6)",
            [],
        )
        .unwrap();
    assert!(db
        .connection
        .execute(
            "INSERT INTO lock_in_attempts (lock_in_id, round, mistake_id, try_number, input, answer, passed, created_at)
             VALUES (1, 5, 1, 1, 'typed', 'x', 0, 6)",
            [],
        )
        .is_err());
    drop(db);
    let _ = std::fs::remove_file(path);
}

#[test]
fn migrates_version_thirty_four_keeping_steering_and_allowing_crutch_steering() {
    let path = test_database_path();
    let mut db = SessionDatabase::open(&path).unwrap();
    let session = db.create_session("Q?").unwrap();
    db.save_turn_with_steering(
        session,
        1,
        &StoredTurn {
            learner: "text".into(),
            assistant_reply: "Reply".into(),
            assistant_question: "Next?".into(),
            answered_by: None,
        },
        "voice",
        (None, None),
        Some((learning_targets::SteeringKind::Rule, 4)),
    )
    .unwrap();
    db.connection
        .execute_batch(
            "DROP TABLE crutch_targets; DROP TABLE crutch_verdicts;
             ALTER TABLE turn_steering RENAME TO turn_steering_old;
             CREATE TABLE turn_steering (
                session_id INTEGER NOT NULL, sequence INTEGER NOT NULL,
                item_type TEXT NOT NULL CHECK(item_type IN ('mistake', 'phrase', 'rule')),
                item_id INTEGER NOT NULL, PRIMARY KEY(session_id, sequence),
                FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE CASCADE);
             INSERT INTO turn_steering SELECT * FROM turn_steering_old;
             DROP TABLE turn_steering_old;
             PRAGMA user_version = 34;",
        )
        .unwrap();
    drop(db);

    let db = SessionDatabase::open(&path).unwrap();

    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    let kept: (String, i64) = db
        .connection
        .query_row("SELECT item_type, item_id FROM turn_steering", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();
    assert_eq!(kept, ("rule".to_owned(), 4));
    db.connection
        .execute(
            "INSERT INTO crutch_verdicts (phrase, is_crutch, why, situation, replacements, judged_at) VALUES ('a b c', 1, 'w', 's', '[]', 1)",
            [],
        )
        .unwrap();
    db.connection
        .execute(
            "INSERT INTO crutch_targets (phrase, from_session_id, started_at) VALUES ('a b c', 1, 1)",
            [],
        )
        .unwrap();
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn a_crutch_steering_row_is_saved_with_the_turn() {
    let mut db = SessionDatabase::open_in_memory().unwrap();
    let session = db.create_session("Q?").unwrap();
    db.save_turn_with_steering(
        session,
        1,
        &StoredTurn {
            learner: "text".into(),
            assistant_reply: "Reply".into(),
            assistant_question: "Next?".into(),
            answered_by: None,
        },
        "voice",
        (None, None),
        Some((learning_targets::SteeringKind::Crutch, 3)),
    )
    .unwrap();

    let saved: (String, i64) = db
        .connection
        .query_row("SELECT item_type, item_id FROM turn_steering", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();

    assert_eq!(saved, ("crutch".to_owned(), 3));
}

#[test]
fn migrates_version_thirty_six_adding_calque_sources_to_lessons_and_verdicts() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    db.connection
        .execute_batch(
            "ALTER TABLE mistake_lessons DROP COLUMN calque_json;
             ALTER TABLE crutch_verdicts DROP COLUMN calque_json;
             PRAGMA user_version = 36;",
        )
        .unwrap();
    drop(db);

    let db = SessionDatabase::open(&path).unwrap();

    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    db.connection
        .execute_batch(
            "SELECT calque_json FROM mistake_lessons; SELECT calque_json FROM crutch_verdicts;",
        )
        .unwrap();
}

#[test]
fn migrates_version_thirty_nine_adding_connector_targets_and_answer_shapes() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    db.connection
        .execute_batch(
            "DROP TABLE connector_targets; DROP TABLE answer_shapes; PRAGMA user_version = 39;",
        )
        .unwrap();
    drop(db);

    let db = SessionDatabase::open(&path).unwrap();

    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    db.connection
        .execute_batch(
            "INSERT INTO connector_targets (word, from_session_id, started_at) VALUES ('however', 1, 1);
             SELECT word, from_session_id, started_at, done_session_id, done_at FROM connector_targets;
             SELECT session_id, sequence, shape_json, created_at FROM answer_shapes;",
        )
        .unwrap();
    let second = db.connection.execute(
        "INSERT INTO connector_targets (word, from_session_id, started_at) VALUES ('instead', 2, 2)",
        [],
    );
    assert!(second.is_err());
}

#[test]
fn migrates_version_forty_one_turning_the_warm_up_into_fix_yesterday_and_keeping_lessons() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    db.connection
        .execute_batch(
            "DROP TABLE fix_yesterday_items;
             ALTER TABLE lessons RENAME COLUMN fix_yesterday TO warmup;
             INSERT INTO lessons (day, warmup, talk, debrief, lock_in, retell, started_at, updated_at)
             VALUES ('2026-12-10', 'pending', 'pending', 'pending', 'pending', 'pending', 1, 1),
                    ('2026-12-09', 'done', 'done', 'skipped', 'done', 'done', 1, 1);
             PRAGMA user_version = 41;",
        )
        .unwrap();
    drop(db);

    let db = SessionDatabase::open(&path).unwrap();

    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    let steps: Vec<(String, String)> = db
        .connection
        .prepare("SELECT day, fix_yesterday FROM lessons ORDER BY day")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        steps,
        [
            ("2026-12-09".to_string(), "done".to_string()),
            ("2026-12-10".to_string(), "pending".to_string())
        ]
    );
    let refused = db.connection.execute(
        "UPDATE lessons SET fix_yesterday = 'other' WHERE day = '2026-12-10'",
        [],
    );
    assert!(refused.is_err());
    db.connection
        .execute_batch(
            "SELECT day, position, mistake_id, item_json, input, answer, passed, new_step, heard,
                    said_passed, created_at, answered_at, said_at FROM fix_yesterday_items;",
        )
        .unwrap();
}

#[test]
fn migrates_version_forty_nine_adding_the_check_note_and_keeping_the_fixes() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    db.connection
        .execute_batch(
            "ALTER TABLE fix_yesterday_items DROP COLUMN check_note;
             PRAGMA foreign_keys = OFF;
             INSERT INTO fix_yesterday_items
                 (day, position, mistake_id, item_json, input, answer, passed, created_at, answered_at)
             VALUES ('2026-12-20', 0, 1, '{}', 'typed', 'I went home', 0, 1, 2);
             PRAGMA user_version = 49;",
        )
        .unwrap();
    drop(db);

    let db = SessionDatabase::open(&path).unwrap();

    let kept: (String, i64, Option<String>) = db
        .connection
        .query_row(
            "SELECT answer, passed, check_note FROM fix_yesterday_items",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(kept, ("I went home".to_string(), 0, None));
}

#[test]
fn migrates_version_forty_two_adding_phrases_to_lessons_and_the_daily_phrase_table() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    db.connection
        .execute_batch(
            "DROP TABLE daily_phrase_items;
             ALTER TABLE lessons DROP COLUMN phrases;
             INSERT INTO lessons (day, fix_yesterday, talk, debrief, lock_in, retell, started_at, updated_at)
             VALUES ('2026-12-10', 'done', 'pending', 'pending', 'pending', 'pending', 1, 1);
             PRAGMA user_version = 42;",
        )
        .unwrap();
    drop(db);

    let db = SessionDatabase::open(&path).unwrap();

    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    let (fix, phrases): (String, String) = db
        .connection
        .query_row(
            "SELECT fix_yesterday, phrases FROM lessons WHERE day = '2026-12-10'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!((fix.as_str(), phrases.as_str()), ("done", "not_needed"));
    let refused = db.connection.execute(
        "UPDATE lessons SET phrases = 'other' WHERE day = '2026-12-10'",
        [],
    );
    assert!(refused.is_err());
    db.connection
        .execute_batch(
            "INSERT INTO daily_phrase_items (day, position, phrase, normalized_phrase, source, item_json, created_at)
             VALUES ('2026-12-11', 0, 'Keep track of', 'keep track of', 'topic', '{}', 1);
             SELECT day, position, phrase, normalized_phrase, source, item_json, card_id, met_at,
                    build_passed, build_answer, build_input, build_at, fill_passed, fill_answer,
                    fill_input, fill_at, use_answer, use_used, use_tries, use_input, use_at,
                    created_at FROM daily_phrase_items;",
        )
        .unwrap();
}

#[test]
fn migrates_version_forty_three_adding_length_listen_write_and_model_answers() {
    let path = test_database_path();
    let db = SessionDatabase::open(&path).unwrap();
    db.connection
        .execute_batch(
            "DROP TABLE model_answers;
             ALTER TABLE lessons DROP COLUMN length;
             ALTER TABLE lessons DROP COLUMN listen;
             ALTER TABLE lessons DROP COLUMN write;
             INSERT INTO lessons (day, fix_yesterday, phrases, talk, debrief, lock_in, retell, started_at, updated_at)
             VALUES ('2026-12-10', 'done', 'done', 'pending', 'pending', 'pending', 'pending', 1, 1);
             PRAGMA user_version = 43;",
        )
        .unwrap();
    drop(db);

    let db = SessionDatabase::open(&path).unwrap();

    let version: i64 = db
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    let (length, listen, write): (String, String, String) = db
        .connection
        .query_row(
            "SELECT length, listen, write FROM lessons WHERE day = '2026-12-10'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        (length.as_str(), listen.as_str(), write.as_str()),
        ("standard", "not_needed", "not_needed")
    );
    assert!(db
        .connection
        .execute("UPDATE lessons SET length = 'huge'", [])
        .is_err());
    assert!(db
        .connection
        .execute("UPDATE lessons SET listen = 'other'", [])
        .is_err());
    db.connection
        .execute_batch(
            "INSERT INTO model_answers (day, status, question, sentences_json, created_at, updated_at)
             VALUES ('2026-12-11', 'preparing', 'Q?', '[]', 1, 1);",
        )
        .unwrap();
    assert!(db
        .connection
        .execute("UPDATE model_answers SET status = 'other'", [])
        .is_err());
}
