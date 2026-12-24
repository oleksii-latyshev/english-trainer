use super::SCHEMA_VERSION;
use rusqlite::Connection;

pub(super) fn migrate(connection: &Connection) -> rusqlite::Result<()> {
    let mut version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version < 1 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                mode TEXT NOT NULL,
                scenario TEXT NOT NULL,
                started_at INTEGER NOT NULL,
                ended_at INTEGER,
                conversation_provider TEXT NOT NULL DEFAULT 'agy',
                opening_question TEXT NOT NULL
            );
            CREATE UNIQUE INDEX one_active_session ON sessions ((1)) WHERE ended_at IS NULL;
            CREATE TABLE turns (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
                sequence INTEGER NOT NULL,
                user_transcript TEXT NOT NULL,
                assistant_reply TEXT NOT NULL,
                assistant_question TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                UNIQUE(session_id, sequence)
            );
            ",
        )?;
        transaction.pragma_update(None, "user_version", 1)?;
        transaction.commit()?;
        version = 1;
    }
    if version < 2 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE turn_feedback (
                session_id INTEGER NOT NULL,
                sequence INTEGER NOT NULL,
                feedback_json TEXT NOT NULL,
                PRIMARY KEY(session_id, sequence),
                FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE CASCADE
            );
            CREATE TABLE attempt_comparisons (
                session_id INTEGER NOT NULL,
                sequence INTEGER NOT NULL,
                comparison_json TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                PRIMARY KEY(session_id, sequence),
                FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE CASCADE
            );",
        )?;
        transaction.pragma_update(None, "user_version", 2)?;
        transaction.commit()?;
        version = 2;
    }
    if version < 3 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE mistakes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                normalized_key TEXT NOT NULL UNIQUE,
                category TEXT NOT NULL,
                original_example TEXT NOT NULL,
                corrected_example TEXT NOT NULL,
                explanation TEXT NOT NULL,
                severity TEXT,
                confidence REAL,
                times_seen INTEGER NOT NULL DEFAULT 1,
                times_correct_afterwards INTEGER NOT NULL DEFAULT 0,
                last_seen_at INTEGER NOT NULL,
                last_reviewed_at INTEGER,
                next_review_at INTEGER NOT NULL,
                interval_days INTEGER NOT NULL DEFAULT 1,
                ease_factor REAL NOT NULL DEFAULT 2.5,
                status TEXT NOT NULL DEFAULT 'new'
            );
            CREATE TABLE mistake_occurrences (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                mistake_id INTEGER NOT NULL REFERENCES mistakes(id) ON DELETE CASCADE,
                session_id INTEGER NOT NULL,
                sequence INTEGER NOT NULL,
                created_at INTEGER NOT NULL,
                UNIQUE(session_id, sequence),
                FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE CASCADE
            );
            CREATE TABLE phrase_cards (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                phrase TEXT NOT NULL,
                normalized_phrase TEXT NOT NULL UNIQUE,
                meaning_or_note TEXT NOT NULL,
                session_id INTEGER,
                sequence INTEGER,
                created_at INTEGER NOT NULL,
                last_reviewed_at INTEGER,
                next_review_at INTEGER NOT NULL,
                interval_days INTEGER NOT NULL DEFAULT 1,
                ease_factor REAL NOT NULL DEFAULT 2.5,
                status TEXT NOT NULL DEFAULT 'learning',
                FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE SET NULL
            );
            CREATE TABLE review_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                item_type TEXT NOT NULL,
                item_id INTEGER NOT NULL,
                response TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                mistake_id INTEGER REFERENCES mistakes(id) ON DELETE CASCADE,
                phrase_id INTEGER REFERENCES phrase_cards(id) ON DELETE CASCADE
            );
            CREATE INDEX idx_mistakes_next_review ON mistakes(next_review_at);
            CREATE INDEX idx_phrase_cards_next_review ON phrase_cards(next_review_at);
            CREATE INDEX idx_review_events_item ON review_events(item_type, item_id);",
        )?;
        transaction.pragma_update(None, "user_version", 3)?;
        transaction.commit()?;
        version = 3;
    }
    if version < 4 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE session_phrase_recalls (
                session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
                phrase_id INTEGER NOT NULL REFERENCES phrase_cards(id) ON DELETE CASCADE,
                transcript TEXT NOT NULL,
                wording_observed INTEGER NOT NULL,
                created_at INTEGER NOT NULL,
                PRIMARY KEY(session_id, phrase_id)
            );",
        )?;
        transaction.pragma_update(None, "user_version", 4)?;
        transaction.commit()?;
        version = 4;
    }
    if version < 5 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE memory_review_runs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                started_at INTEGER NOT NULL,
                completed_at INTEGER
            );
            CREATE UNIQUE INDEX one_active_memory_review_run ON memory_review_runs ((1)) WHERE completed_at IS NULL;
            CREATE TABLE memory_review_items (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                run_id INTEGER NOT NULL REFERENCES memory_review_runs(id) ON DELETE CASCADE,
                position INTEGER NOT NULL,
                item_type TEXT NOT NULL,
                item_id INTEGER NOT NULL,
                cue TEXT NOT NULL,
                target TEXT NOT NULL,
                transcript TEXT,
                wording_observed INTEGER,
                saved_response TEXT,
                next_review_at INTEGER,
                interval_days INTEGER,
                status TEXT,
                saved_at INTEGER,
                UNIQUE(run_id, position),
                UNIQUE(run_id, item_type, item_id)
            );
            CREATE INDEX idx_memory_review_items_run ON memory_review_items(run_id);",
        )?;
        transaction.pragma_update(None, "user_version", 5)?;
        transaction.commit()?;
        version = 5;
    }
    if version < 6 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE turn_usage_assessments (
                session_id INTEGER NOT NULL,
                sequence INTEGER NOT NULL,
                assessed_at INTEGER NOT NULL,
                assessment_json TEXT NOT NULL,
                PRIMARY KEY(session_id, sequence),
                FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE CASCADE
            );
            CREATE TABLE learning_usage_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                item_type TEXT NOT NULL,
                item_id INTEGER NOT NULL,
                session_id INTEGER NOT NULL,
                sequence INTEGER NOT NULL,
                origin TEXT NOT NULL,
                original_turn_time INTEGER NOT NULL,
                outcome TEXT NOT NULL,
                exact_excerpt TEXT NOT NULL,
                confidence REAL NOT NULL,
                created_at INTEGER NOT NULL,
                FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE CASCADE
            );
            CREATE INDEX idx_learning_usage_events_item ON learning_usage_events(item_type, item_id);
            CREATE INDEX idx_learning_usage_events_turn ON learning_usage_events(session_id, sequence);
            CREATE UNIQUE INDEX idx_learning_usage_origin_identity
                ON learning_usage_events(session_id, sequence, item_type, item_id, origin);
            CREATE TABLE learning_usage_counter_baselines (
                item_id INTEGER PRIMARY KEY REFERENCES mistakes(id) ON DELETE CASCADE,
                baseline_count INTEGER NOT NULL
            );
            INSERT INTO learning_usage_counter_baselines (item_id, baseline_count)
                SELECT id, times_correct_afterwards FROM mistakes;
            CREATE TABLE session_cue_exposures (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
                item_type TEXT,
                item_id INTEGER,
                exposed_at INTEGER NOT NULL
            );
            CREATE INDEX idx_session_cue_exposures_session ON session_cue_exposures(session_id);",
        )?;
        transaction.pragma_update(None, "user_version", 6)?;
        transaction.commit()?;
        version = 6;
    }
    if version < 7 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch("CREATE TABLE ai_settings (id INTEGER PRIMARY KEY CHECK(id = 1), settings_json TEXT NOT NULL);")?;
        transaction.pragma_update(None, "user_version", 7)?;
        transaction.commit()?;
    }
    if version < 8 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch("CREATE TABLE IF NOT EXISTS turn_input_sources (
            session_id INTEGER NOT NULL,
            sequence INTEGER NOT NULL,
            input_source TEXT NOT NULL CHECK(input_source IN ('voice', 'edited', 'text')),
            PRIMARY KEY(session_id, sequence),
            FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE CASCADE
        );")?;
        transaction.pragma_update(None, "user_version", 8)?;
        transaction.commit()?;
        version = 8;
    }
    if version < 9 {
        let transaction = connection.unchecked_transaction()?;
        for (column, kind) in [
            ("answered_by_provider", "TEXT"),
            ("answered_by_model", "TEXT"),
            ("answered_by_backup", "INTEGER"),
        ] {
            if !has_column(&transaction, "turns", column)? {
                transaction
                    .execute_batch(&format!("ALTER TABLE turns ADD COLUMN {column} {kind};"))?;
            }
        }
        transaction.pragma_update(None, "user_version", 9)?;
        transaction.commit()?;
        version = 9;
    }
    if version < 10 {
        let transaction = connection.unchecked_transaction()?;
        for column in ["reply_ms", "answer_duration_ms"] {
            if !has_column(&transaction, "turns", column)? {
                transaction.execute_batch(&format!(
                    "ALTER TABLE turns ADD COLUMN {column} INTEGER CHECK({column} IS NULL OR {column} >= 0);"
                ))?;
            }
        }
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS answer_help_uses (
            session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
            sequence INTEGER NOT NULL CHECK(sequence >= 1),
            PRIMARY KEY(session_id, sequence)
        );",
        )?;
        transaction.pragma_update(None, "user_version", 10)?;
        transaction.commit()?;
        version = 10;
    }
    if version < 11 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS coaching_failures (
            session_id INTEGER NOT NULL,
            sequence INTEGER NOT NULL,
            failed_attempts INTEGER NOT NULL CHECK(failed_attempts >= 0),
            PRIMARY KEY(session_id, sequence),
            FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE CASCADE
        );",
        )?;
        transaction.pragma_update(None, "user_version", 11)?;
        transaction.commit()?;
        version = 11;
    }
    if version < 12 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS api_usage_days (
            day TEXT NOT NULL,
            source TEXT NOT NULL,
            model TEXT NOT NULL,
            requests INTEGER NOT NULL CHECK(requests >= 0),
            PRIMARY KEY(day, source, model)
        );
        CREATE TABLE IF NOT EXISTS api_usage_last_limit (
            source TEXT PRIMARY KEY,
            occurred_at_ms INTEGER NOT NULL,
            model TEXT NOT NULL,
            message TEXT NOT NULL,
            resets_at_ms INTEGER
        );",
        )?;
        transaction.pragma_update(None, "user_version", 12)?;
        transaction.commit()?;
        version = 12;
    }
    if version < 13 {
        let transaction = connection.unchecked_transaction()?;
        let is_new: bool = transaction.query_row(
            "SELECT COUNT(*) = 0 FROM sqlite_master WHERE name = 'glossary_terms'",
            [],
            |row| row.get(0),
        )?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS speech_settings (
                id INTEGER PRIMARY KEY CHECK(id = 1),
                model_file TEXT NOT NULL,
                keep_raw_audio INTEGER NOT NULL DEFAULT 0 CHECK(keep_raw_audio IN (0, 1))
            );
            CREATE TABLE IF NOT EXISTS glossary_terms (
                position INTEGER PRIMARY KEY,
                term TEXT NOT NULL
            );",
        )?;
        for (position, term) in crate::speech_recognition::SEED_GLOSSARY
            .iter()
            .enumerate()
            .filter(|_| is_new)
        {
            transaction.execute(
                "INSERT INTO glossary_terms(position, term) VALUES(?1, ?2)",
                rusqlite::params![position as i64, term],
            )?;
        }
        transaction.pragma_update(None, "user_version", 13)?;
        transaction.commit()?;
        version = 13;
    }
    if version < 14 {
        let transaction = connection.unchecked_transaction()?;
        let has_live_transcript: bool = transaction.query_row(
            "SELECT COUNT(*) > 0 FROM pragma_table_info('speech_settings') WHERE name = 'live_transcript'",
            [],
            |row| row.get(0),
        )?;
        if !has_live_transcript {
            transaction.execute_batch(
                "ALTER TABLE speech_settings
                    ADD COLUMN live_transcript INTEGER NOT NULL DEFAULT 1 CHECK(live_transcript IN (0, 1));",
            )?;
        }
        transaction.execute(
            "UPDATE speech_settings SET model_file = '' WHERE model_file = 'ggml-base.en.bin'",
            [],
        )?;
        transaction.pragma_update(None, "user_version", 14)?;
        transaction.commit()?;
        version = 14;
    }
    if version < 15 {
        let transaction = connection.unchecked_transaction()?;
        for (column, kind, default_val) in [
            ("topic_id", "TEXT", "'free_conversation'"),
            ("topic_label", "TEXT", "'Free conversation'"),
            ("topic_custom", "TEXT", "NULL"),
            ("duration_goal_seconds", "INTEGER", "600"),
            ("active_duration_ms", "INTEGER", "0"),
        ] {
            if !has_column(&transaction, "sessions", column)? {
                transaction.execute_batch(&format!(
                    "ALTER TABLE sessions ADD COLUMN {column} {kind} DEFAULT {default_val};"
                ))?;
            }
        }
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS personal_profile (
                id INTEGER PRIMARY KEY CHECK(id = 1),
                role TEXT NOT NULL DEFAULT '',
                stack TEXT NOT NULL DEFAULT '',
                interests TEXT NOT NULL DEFAULT '',
                goals TEXT NOT NULL DEFAULT ''
            );
            INSERT OR IGNORE INTO personal_profile (id, role, stack, interests, goals)
            VALUES (1, '', '', '', '');",
        )?;
        transaction.execute(
            "UPDATE sessions SET active_duration_ms = MAX(0, ended_at - started_at)
             WHERE ended_at IS NOT NULL AND active_duration_ms = 0",
            [],
        )?;
        transaction.pragma_update(None, "user_version", 15)?;
        transaction.commit()?;
        version = 15;
    }
    if version < 16 {
        let transaction = connection.unchecked_transaction()?;
        for (column, kind, default_val) in [
            ("practice_mode", "TEXT NOT NULL", "'voice'"),
            ("practice_phase", "TEXT NOT NULL", "'speaking'"),
            ("written_turn_count", "INTEGER NOT NULL", "0"),
        ] {
            if !has_column(&transaction, "sessions", column)? {
                transaction.execute_batch(&format!(
                    "ALTER TABLE sessions ADD COLUMN {column} {kind} DEFAULT {default_val};"
                ))?;
            }
        }
        transaction.pragma_update(None, "user_version", 16)?;
        transaction.commit()?;
        version = 16;
    }
    if version < 17 {
        let transaction = connection.unchecked_transaction()?;
        if !has_column(&transaction, "sessions", "is_mistake_practice")? {
            transaction.execute_batch(
                "ALTER TABLE sessions ADD COLUMN is_mistake_practice INTEGER NOT NULL DEFAULT 0;",
            )?;
        }
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS mistake_practice_questions (
                session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
                position INTEGER NOT NULL CHECK(position BETWEEN 1 AND 5),
                mistake_id INTEGER NOT NULL,
                original TEXT NOT NULL,
                corrected TEXT NOT NULL,
                question TEXT NOT NULL,
                PRIMARY KEY(session_id, position)
            );
            CREATE INDEX IF NOT EXISTS idx_mistake_practice_questions_session
                ON mistake_practice_questions(session_id);",
        )?;
        transaction.pragma_update(None, "user_version", 17)?;
        transaction.commit()?;
        version = 17;
    }
    if version < 18 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS translation_settings (
                id INTEGER PRIMARY KEY CHECK(id = 1),
                native_language TEXT NOT NULL DEFAULT 'ru'
            );
            INSERT OR IGNORE INTO translation_settings (id, native_language) VALUES (1, 'ru');",
        )?;
        transaction.pragma_update(None, "user_version", 18)?;
        transaction.commit()?;
        version = 18;
    }
    if version < 19 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS session_wrapups (
                session_id INTEGER PRIMARY KEY REFERENCES sessions(id) ON DELETE CASCADE,
                state TEXT NOT NULL CHECK(state IN ('pending', 'ready', 'failed')),
                result_json TEXT,
                error_json TEXT
            );",
        )?;
        transaction.pragma_update(None, "user_version", 19)?;
        transaction.commit()?;
        version = 19;
    }
    if version < 20 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS review_material_preparations (
                run_id INTEGER PRIMARY KEY REFERENCES memory_review_runs(id) ON DELETE CASCADE,
                state TEXT NOT NULL CHECK(state IN ('pending', 'ready', 'failed')),
                result_json TEXT, error_json TEXT
            );",
        )?;
        if !has_column(&transaction, "memory_review_items", "is_cued")? {
            transaction.execute_batch(
                "ALTER TABLE memory_review_items ADD COLUMN is_cued INTEGER NOT NULL DEFAULT 0;",
            )?;
        }
        transaction.pragma_update(None, "user_version", 20)?;
        transaction.commit()?;
        version = 20;
    }
    if version < 21 {
        let transaction = connection.unchecked_transaction()?;
        if !has_column(&transaction, "personal_profile", "name")? {
            transaction.execute_batch(
                "ALTER TABLE personal_profile ADD COLUMN name TEXT NOT NULL DEFAULT '';",
            )?;
        }
        transaction.pragma_update(None, "user_version", 21)?;
        transaction.commit()?;
        version = 21;
    }
    if version < 22 {
        let transaction = connection.unchecked_transaction()?;
        if !has_column(&transaction, "memory_review_runs", "is_on_demand")? {
            transaction.execute_batch(
                "ALTER TABLE memory_review_runs ADD COLUMN is_on_demand INTEGER NOT NULL DEFAULT 0;",
            )?;
        }
        transaction.pragma_update(None, "user_version", 22)?;
        transaction.commit()?;
        version = 22;
    }
    if version < 23 {
        let transaction = connection.unchecked_transaction()?;
        for (column, definition) in [
            ("rule_key", "TEXT"),
            ("ladder_step", "INTEGER NOT NULL DEFAULT 1"),
            ("fixed_at", "INTEGER"),
            ("step4_pass_days", "INTEGER NOT NULL DEFAULT 0"),
        ] {
            if !has_column(&transaction, "mistakes", column)? {
                transaction.execute_batch(&format!(
                    "ALTER TABLE mistakes ADD COLUMN {column} {definition};"
                ))?;
            }
        }
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS mistake_lessons (
                mistake_id INTEGER PRIMARY KEY REFERENCES mistakes(id) ON DELETE CASCADE,
                state TEXT NOT NULL CHECK(state IN ('pending', 'ready', 'failed')),
                explanation TEXT NOT NULL DEFAULT '',
                contrast_json TEXT NOT NULL DEFAULT '[]',
                examples_json TEXT NOT NULL DEFAULT '[]',
                word_json TEXT,
                gaps_json TEXT NOT NULL DEFAULT '[]',
                accepted_json TEXT NOT NULL DEFAULT '[]',
                situations_json TEXT NOT NULL DEFAULT '[]',
                failures INTEGER NOT NULL DEFAULT 0,
                updated_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS rule_cards (
                rule_key TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                summary TEXT NOT NULL,
                body TEXT NOT NULL,
                examples_json TEXT NOT NULL DEFAULT '[]'
            );
            CREATE TABLE IF NOT EXISTS rule_relapses (
                rule_key TEXT NOT NULL,
                session_id INTEGER NOT NULL,
                sequence INTEGER NOT NULL,
                created_at INTEGER NOT NULL,
                PRIMARY KEY(rule_key, session_id, sequence)
            );
            CREATE INDEX IF NOT EXISTS idx_mistakes_rule_key ON mistakes(rule_key);",
        )?;
        transaction.pragma_update(None, "user_version", 23)?;
        transaction.commit()?;
        version = 23;
    }
    if version < 24 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS mistake_runs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kind TEXT NOT NULL CHECK(kind IN ('due', 'one', 'rule')),
                rule_key TEXT,
                items_json TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                finished_at INTEGER
            );
            CREATE TABLE IF NOT EXISTS mistake_attempts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                mistake_id INTEGER NOT NULL REFERENCES mistakes(id) ON DELETE CASCADE,
                run_id INTEGER NOT NULL REFERENCES mistake_runs(id) ON DELETE CASCADE,
                step INTEGER NOT NULL CHECK(step BETWEEN 1 AND 4),
                input TEXT NOT NULL CHECK(input IN ('typed', 'spoken')),
                answer TEXT NOT NULL,
                outcome TEXT NOT NULL CHECK(outcome IN ('pass', 'miss', 'checking', 'retry')),
                checked_by TEXT NOT NULL CHECK(checked_by IN ('local', 'ai')),
                note TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_mistake_attempts_run ON mistake_attempts(run_id);
            CREATE INDEX IF NOT EXISTS idx_mistake_attempts_mistake ON mistake_attempts(mistake_id, step);
            CREATE UNIQUE INDEX IF NOT EXISTS idx_mistake_attempts_one_answer
                ON mistake_attempts(run_id, mistake_id) WHERE outcome != 'retry';
            CREATE UNIQUE INDEX IF NOT EXISTS idx_mistake_attempts_one_retry
                ON mistake_attempts(run_id, mistake_id) WHERE outcome = 'retry';",
        )?;
        transaction.pragma_update(None, "user_version", 24)?;
        transaction.commit()?;
        version = 24;
    }
    if version < 25 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS turn_steering (
                session_id INTEGER NOT NULL,
                sequence INTEGER NOT NULL,
                item_type TEXT NOT NULL CHECK(item_type IN ('mistake', 'phrase')),
                item_id INTEGER NOT NULL,
                PRIMARY KEY(session_id, sequence),
                FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE CASCADE
            );",
        )?;
        transaction.pragma_update(None, "user_version", 25)?;
        transaction.commit()?;
        version = 25;
    }
    if version < 26 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute(
            "UPDATE mistake_lessons SET state = 'pending', failures = 0 WHERE state = 'failed'",
            [],
        )?;
        transaction.pragma_update(None, "user_version", 26)?;
        transaction.commit()?;
        version = 26;
    }
    if version < 27 {
        connection.pragma_update(None, "foreign_keys", "OFF")?;
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE turn_steering_next (
                session_id INTEGER NOT NULL,
                sequence INTEGER NOT NULL,
                item_type TEXT NOT NULL CHECK(item_type IN ('mistake', 'phrase', 'rule')),
                item_id INTEGER NOT NULL,
                PRIMARY KEY(session_id, sequence),
                FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE CASCADE
            );
            INSERT INTO turn_steering_next SELECT session_id, sequence, item_type, item_id FROM turn_steering;
            DROP TABLE turn_steering;
            ALTER TABLE turn_steering_next RENAME TO turn_steering;",
        )?;
        transaction.pragma_update(None, "user_version", 27)?;
        transaction.commit()?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        version = 27;
    }
    if version < 28 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS translation_cache (
                text TEXT NOT NULL,
                native_language TEXT NOT NULL,
                translation TEXT NOT NULL,
                created_at_ms INTEGER NOT NULL,
                PRIMARY KEY(text, native_language)
            );",
        )?;
        transaction.pragma_update(None, "user_version", 28)?;
        transaction.commit()?;
        version = 28;
    }
    if version < 29 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS say_better_reviews (
                session_id INTEGER NOT NULL,
                sequence INTEGER NOT NULL,
                passes INTEGER NOT NULL DEFAULT 0,
                interval_days INTEGER NOT NULL DEFAULT 1,
                due_day INTEGER NOT NULL,
                last_pass_day INTEGER,
                is_done INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY(session_id, sequence),
                FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE CASCADE
            );",
        )?;
        transaction.pragma_update(None, "user_version", 29)?;
        transaction.commit()?;
        version = 29;
    }
    if version < 30 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS retell_rounds (
                session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
                round INTEGER NOT NULL,
                transcript TEXT NOT NULL,
                duration_ms INTEGER NOT NULL,
                long_pauses INTEGER NOT NULL,
                PRIMARY KEY(session_id, round)
            );",
        )?;
        transaction.pragma_update(None, "user_version", 30)?;
        transaction.commit()?;
    }
    if version < 31 {
        let transaction = connection.unchecked_transaction()?;
        if !has_column(&transaction, "sessions", "interview_plan")? {
            transaction.execute_batch("ALTER TABLE sessions ADD COLUMN interview_plan TEXT;")?;
        }
        transaction.pragma_update(None, "user_version", 31)?;
        transaction.commit()?;
        version = 31;
    }
    if version < 32 {
        connection.pragma_update(None, "foreign_keys", "OFF")?;
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE mistake_attempts_next (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                mistake_id INTEGER NOT NULL REFERENCES mistakes(id) ON DELETE CASCADE,
                run_id INTEGER NOT NULL REFERENCES mistake_runs(id) ON DELETE CASCADE,
                step INTEGER NOT NULL CHECK(step BETWEEN 0 AND 4),
                input TEXT NOT NULL CHECK(input IN ('typed', 'spoken')),
                answer TEXT NOT NULL,
                outcome TEXT NOT NULL CHECK(outcome IN ('pass', 'miss', 'checking', 'retry')),
                checked_by TEXT NOT NULL CHECK(checked_by IN ('local', 'ai')),
                note TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL
            );
            INSERT INTO mistake_attempts_next SELECT id, mistake_id, run_id, step, input, answer,
                outcome, checked_by, note, created_at FROM mistake_attempts;
            DROP TABLE mistake_attempts;
            ALTER TABLE mistake_attempts_next RENAME TO mistake_attempts;
            CREATE INDEX idx_mistake_attempts_run ON mistake_attempts(run_id);
            CREATE INDEX idx_mistake_attempts_mistake ON mistake_attempts(mistake_id, step);
            CREATE UNIQUE INDEX idx_mistake_attempts_one_answer
                ON mistake_attempts(run_id, mistake_id) WHERE outcome != 'retry';
            CREATE UNIQUE INDEX idx_mistake_attempts_one_retry
                ON mistake_attempts(run_id, mistake_id) WHERE outcome = 'retry';
            UPDATE mistakes SET status = 'archived'
             WHERE status != 'archived'
               AND last_seen_at < CAST(strftime('%s', 'now') AS INTEGER) * 1000 - 14 * 86400000;
             UPDATE mistake_runs SET finished_at = CAST(strftime('%s', 'now') AS INTEGER) * 1000
             WHERE finished_at IS NULL;",
        )?;
        transaction.pragma_update(None, "user_version", 32)?;
        transaction.commit()?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
    }
    if version < 33 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS lock_ins (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id INTEGER NOT NULL UNIQUE REFERENCES sessions(id) ON DELETE CASCADE,
                items_json TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                finished_at INTEGER
            );
            CREATE TABLE IF NOT EXISTS lock_in_attempts (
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
            );",
        )?;
        transaction.pragma_update(None, "user_version", 33)?;
        transaction.commit()?;
    }
    if version < 34 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS phrase_drills (
                session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
                phrase_key TEXT NOT NULL,
                position INTEGER NOT NULL,
                phrase TEXT NOT NULL,
                said TEXT,
                status TEXT NOT NULL CHECK(status IN ('pending', 'ready', 'failed')),
                content_json TEXT,
                updated_at INTEGER NOT NULL,
                PRIMARY KEY(session_id, phrase_key)
            );
            CREATE TABLE IF NOT EXISTS phrase_drill_attempts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id INTEGER NOT NULL,
                phrase_key TEXT NOT NULL,
                step TEXT NOT NULL CHECK(step IN ('learn', 'fill', 'say')),
                try_number INTEGER NOT NULL CHECK(try_number IN (1, 2)),
                passed INTEGER NOT NULL CHECK(passed IN (0, 1)),
                created_at INTEGER NOT NULL,
                UNIQUE(session_id, phrase_key, step, try_number),
                FOREIGN KEY(session_id, phrase_key)
                    REFERENCES phrase_drills(session_id, phrase_key) ON DELETE CASCADE
            );",
        )?;
        transaction.pragma_update(None, "user_version", 34)?;
        transaction.commit()?;
    }
    if version < 35 {
        connection.pragma_update(None, "foreign_keys", "OFF")?;
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS crutch_verdicts (
                phrase TEXT PRIMARY KEY,
                is_crutch INTEGER NOT NULL,
                why TEXT NOT NULL,
                situation TEXT NOT NULL,
                replacements TEXT NOT NULL,
                judged_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS crutch_targets (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                phrase TEXT NOT NULL UNIQUE,
                mistake_id INTEGER REFERENCES mistakes(id) ON DELETE SET NULL,
                from_session_id INTEGER NOT NULL,
                started_at INTEGER NOT NULL,
                done_session_id INTEGER,
                done_at INTEGER
            );
            CREATE UNIQUE INDEX IF NOT EXISTS one_active_crutch_target ON crutch_targets ((1)) WHERE done_at IS NULL;
            CREATE TABLE turn_steering_next (
                session_id INTEGER NOT NULL,
                sequence INTEGER NOT NULL,
                item_type TEXT NOT NULL CHECK(item_type IN ('mistake', 'phrase', 'rule', 'crutch')),
                item_id INTEGER NOT NULL,
                PRIMARY KEY(session_id, sequence),
                FOREIGN KEY(session_id, sequence) REFERENCES turns(session_id, sequence) ON DELETE CASCADE
            );
            INSERT INTO turn_steering_next SELECT session_id, sequence, item_type, item_id FROM turn_steering;
            DROP TABLE turn_steering;
            ALTER TABLE turn_steering_next RENAME TO turn_steering;",
        )?;
        transaction.pragma_update(None, "user_version", 35)?;
        transaction.commit()?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
    }
    if version < 36 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS pace_target (
                id INTEGER PRIMARY KEY CHECK(id = 1),
                words_per_minute INTEGER NOT NULL
            );",
        )?;
        transaction.pragma_update(None, "user_version", 36)?;
        transaction.commit()?;
    }
    if version < 37 {
        let transaction = connection.unchecked_transaction()?;
        for table in ["mistake_lessons", "crutch_verdicts"] {
            if !has_column(&transaction, table, "calque_json")? {
                transaction
                    .execute_batch(&format!("ALTER TABLE {table} ADD COLUMN calque_json TEXT;"))?;
            }
        }
        transaction.pragma_update(None, "user_version", 37)?;
        transaction.commit()?;
    }
    if version < 38 {
        connection.pragma_update(None, "foreign_keys", "OFF")?;
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE lock_in_attempts_next (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                lock_in_id INTEGER NOT NULL REFERENCES lock_ins(id) ON DELETE CASCADE,
                round INTEGER NOT NULL CHECK(round BETWEEN 0 AND 4),
                mistake_id INTEGER NOT NULL REFERENCES mistakes(id) ON DELETE CASCADE,
                try_number INTEGER NOT NULL CHECK(try_number IN (1, 2)),
                input TEXT NOT NULL CHECK(input IN ('typed', 'spoken', 'shown')),
                answer TEXT NOT NULL,
                passed INTEGER NOT NULL CHECK(passed IN (0, 1)),
                created_at INTEGER NOT NULL,
                UNIQUE(lock_in_id, round, mistake_id, try_number)
            );
            INSERT INTO lock_in_attempts_next
                SELECT id, lock_in_id, round, mistake_id, try_number, input, answer, passed, created_at
                FROM lock_in_attempts;
            DROP TABLE lock_in_attempts;
            ALTER TABLE lock_in_attempts_next RENAME TO lock_in_attempts;
            CREATE TABLE IF NOT EXISTS debrief_self_fixes (
                session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
                sequence INTEGER NOT NULL,
                mistake_id INTEGER NOT NULL REFERENCES mistakes(id) ON DELETE CASCADE,
                input TEXT NOT NULL CHECK(input IN ('typed', 'spoken', 'shown')),
                answer TEXT NOT NULL,
                passed INTEGER NOT NULL CHECK(passed IN (0, 1)),
                new_step INTEGER,
                created_at INTEGER NOT NULL,
                PRIMARY KEY(session_id, sequence)
            );",
        )?;
        transaction.pragma_update(None, "user_version", 38)?;
        transaction.commit()?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
    }
    if version < 39 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS lessons (
                day TEXT PRIMARY KEY,
                warmup TEXT NOT NULL CHECK(warmup IN ('pending', 'done', 'skipped', 'not_needed')),
                talk TEXT NOT NULL CHECK(talk IN ('pending', 'done', 'skipped', 'not_needed')),
                debrief TEXT NOT NULL CHECK(debrief IN ('pending', 'done', 'skipped', 'not_needed')),
                lock_in TEXT NOT NULL CHECK(lock_in IN ('pending', 'done', 'skipped', 'not_needed')),
                retell TEXT NOT NULL CHECK(retell IN ('pending', 'done', 'skipped', 'not_needed')),
                session_id INTEGER,
                retell_session_id INTEGER,
                retell_words_per_minute INTEGER,
                started_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );",
        )?;
        transaction.pragma_update(None, "user_version", 39)?;
        transaction.commit()?;
    }
    if version < 40 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS connector_targets (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                word TEXT NOT NULL UNIQUE,
                from_session_id INTEGER NOT NULL,
                started_at INTEGER NOT NULL,
                done_session_id INTEGER,
                done_at INTEGER
            );
            CREATE UNIQUE INDEX IF NOT EXISTS one_active_connector_target ON connector_targets ((1)) WHERE done_at IS NULL;
            CREATE TABLE IF NOT EXISTS answer_shapes (
                session_id INTEGER PRIMARY KEY REFERENCES sessions(id) ON DELETE CASCADE,
                sequence INTEGER NOT NULL,
                shape_json TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );",
        )?;
        transaction.pragma_update(None, "user_version", 40)?;
        transaction.commit()?;
    }
    if version < 41 {
        let transaction = connection.unchecked_transaction()?;
        if !has_column(&transaction, "coaching_failures", "reason")? {
            transaction.execute_batch("ALTER TABLE coaching_failures ADD COLUMN reason TEXT;")?;
        }
        transaction.pragma_update(None, "user_version", 41)?;
        transaction.commit()?;
    }
    if version < 42 {
        let transaction = connection.unchecked_transaction()?;
        if has_column(&transaction, "lessons", "warmup")? {
            transaction
                .execute_batch("ALTER TABLE lessons RENAME COLUMN warmup TO fix_yesterday;")?;
        }
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS fix_yesterday_items (
                day TEXT NOT NULL,
                position INTEGER NOT NULL,
                mistake_id INTEGER NOT NULL REFERENCES mistakes(id) ON DELETE CASCADE,
                item_json TEXT NOT NULL,
                input TEXT CHECK(input IN ('typed', 'spoken', 'shown')),
                answer TEXT,
                passed INTEGER CHECK(passed IN (0, 1)),
                new_step INTEGER,
                heard TEXT,
                said_passed INTEGER CHECK(said_passed IN (0, 1)),
                created_at INTEGER NOT NULL,
                answered_at INTEGER,
                said_at INTEGER,
                PRIMARY KEY(day, position)
            );",
        )?;
        transaction.pragma_update(None, "user_version", 42)?;
        transaction.commit()?;
    }
    if version < 43 {
        let transaction = connection.unchecked_transaction()?;
        if !has_column(&transaction, "lessons", "phrases")? {
            transaction.execute_batch(
                "ALTER TABLE lessons ADD COLUMN phrases TEXT NOT NULL DEFAULT 'not_needed'
                    CHECK(phrases IN ('pending', 'done', 'skipped', 'not_needed'));",
            )?;
        }
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS daily_phrase_items (
                day TEXT NOT NULL,
                position INTEGER NOT NULL,
                phrase TEXT NOT NULL,
                normalized_phrase TEXT NOT NULL,
                source TEXT NOT NULL,
                item_json TEXT NOT NULL,
                card_id INTEGER REFERENCES phrase_cards(id) ON DELETE SET NULL,
                met_at INTEGER,
                build_passed INTEGER CHECK(build_passed IN (0, 1)),
                build_answer TEXT,
                build_input TEXT CHECK(build_input IN ('typed', 'spoken')),
                build_at INTEGER,
                fill_passed INTEGER CHECK(fill_passed IN (0, 1)),
                fill_answer TEXT,
                fill_input TEXT CHECK(fill_input IN ('typed', 'spoken')),
                fill_at INTEGER,
                use_answer TEXT,
                use_used INTEGER NOT NULL DEFAULT 0 CHECK(use_used IN (0, 1)),
                use_tries INTEGER NOT NULL DEFAULT 0,
                use_input TEXT CHECK(use_input IN ('typed', 'spoken')),
                use_at INTEGER,
                created_at INTEGER NOT NULL,
                PRIMARY KEY(day, position)
            );
            CREATE INDEX IF NOT EXISTS daily_phrase_items_by_phrase
                ON daily_phrase_items(normalized_phrase);",
        )?;
        transaction.pragma_update(None, "user_version", 43)?;
        transaction.commit()?;
    }
    if version < 44 {
        let transaction = connection.unchecked_transaction()?;
        if !has_column(&transaction, "lessons", "length")? {
            transaction.execute_batch(
                "ALTER TABLE lessons ADD COLUMN length TEXT NOT NULL DEFAULT 'standard'
                    CHECK(length IN ('standard', 'long'));",
            )?;
        }
        for step in ["listen", "write"] {
            if !has_column(&transaction, "lessons", step)? {
                transaction.execute_batch(&format!(
                    "ALTER TABLE lessons ADD COLUMN {step} TEXT NOT NULL DEFAULT 'not_needed'
                        CHECK({step} IN ('pending', 'done', 'skipped', 'not_needed'));"
                ))?;
            }
        }
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS model_answers (
                day TEXT PRIMARY KEY,
                status TEXT NOT NULL CHECK(status IN ('preparing', 'ready', 'failed')),
                question TEXT NOT NULL,
                sentences_json TEXT NOT NULL,
                failure TEXT,
                shadowed_json TEXT NOT NULL DEFAULT '[]',
                caught_json TEXT NOT NULL DEFAULT '[]',
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );",
        )?;
        transaction.pragma_update(None, "user_version", 44)?;
        transaction.commit()?;
    }
    if version < 45 {
        let transaction = connection.unchecked_transaction()?;
        for column in ["translation_language", "translation"] {
            if !has_column(&transaction, "phrase_drills", column)? {
                transaction.execute_batch(&format!(
                    "ALTER TABLE phrase_drills ADD COLUMN {column} TEXT;"
                ))?;
            }
        }
        transaction.pragma_update(None, "user_version", 45)?;
        transaction.commit()?;
    }
    if version < 46 {
        let transaction = connection.unchecked_transaction()?;
        for column in ["translation_language", "translation"] {
            if !has_column(&transaction, "phrase_cards", column)? {
                transaction.execute_batch(&format!(
                    "ALTER TABLE phrase_cards ADD COLUMN {column} TEXT;"
                ))?;
            }
        }
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS phrase_card_origins (
                card_id INTEGER NOT NULL REFERENCES phrase_cards(id) ON DELETE CASCADE,
                origin TEXT NOT NULL
                    CHECK(origin IN ('phrase_of_the_day', 'debrief', 'other_app', 'check_in')),
                lesson_day TEXT,
                added_at INTEGER NOT NULL,
                PRIMARY KEY(card_id, origin)
            );
            INSERT OR IGNORE INTO phrase_card_origins (card_id, origin, lesson_day, added_at)
                SELECT p.id, 'phrase_of_the_day', MIN(d.day), MIN(d.created_at)
                FROM daily_phrase_items d
                JOIN phrase_cards p ON p.id = d.card_id
                    OR (d.card_id IS NULL AND p.normalized_phrase = d.normalized_phrase)
                GROUP BY p.id;
            INSERT OR IGNORE INTO phrase_card_origins (card_id, origin, lesson_day, added_at)
                SELECT id, 'debrief', NULL, created_at FROM phrase_cards
                WHERE session_id IS NOT NULL;",
        )?;
        transaction.pragma_update(None, "user_version", 46)?;
        transaction.commit()?;
    }
    if version < 47 {
        let transaction = connection.unchecked_transaction()?;
        for column in ["build_prompt", "build_prompt_language"] {
            if !has_column(&transaction, "daily_phrase_items", column)? {
                transaction.execute_batch(&format!(
                    "ALTER TABLE daily_phrase_items ADD COLUMN {column} TEXT;"
                ))?;
            }
        }
        transaction.pragma_update(None, "user_version", 47)?;
        transaction.commit()?;
    }
    if version < 48 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS daily_phrase_reviews (
                day TEXT NOT NULL,
                position INTEGER NOT NULL,
                card_id INTEGER NOT NULL REFERENCES phrase_cards(id) ON DELETE CASCADE,
                source_day TEXT NOT NULL,
                source_position INTEGER NOT NULL,
                answer TEXT,
                input TEXT CHECK(input IN ('typed', 'spoken')),
                used INTEGER NOT NULL DEFAULT 0 CHECK(used IN (0, 1)),
                counted INTEGER NOT NULL DEFAULT 0 CHECK(counted IN (0, 1)),
                answered_at INTEGER,
                created_at INTEGER NOT NULL,
                PRIMARY KEY(day, position)
            );",
        )?;
        transaction.pragma_update(None, "user_version", 48)?;
        transaction.commit()?;
    }
    if version < 49 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS say_it_prompts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                target_kind TEXT NOT NULL CHECK(target_kind IN ('phrase', 'rule')),
                card_id INTEGER REFERENCES phrase_cards(id) ON DELETE CASCADE,
                rule_key TEXT,
                target TEXT NOT NULL,
                source TEXT NOT NULL CHECK(source IN ('due', 'today', 'rule')),
                cue TEXT NOT NULL,
                native_language TEXT NOT NULL,
                english TEXT NOT NULL,
                used_wording TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                answered_at INTEGER,
                passed INTEGER CHECK(passed IN (0, 1)),
                input TEXT CHECK(input IN ('spoken', 'typed'))
            );
            CREATE INDEX IF NOT EXISTS idx_say_it_prompts_open
                ON say_it_prompts(answered_at, created_at);",
        )?;
        transaction.pragma_update(None, "user_version", 49)?;
        transaction.commit()?;
    }
    if version < 50 {
        let transaction = connection.unchecked_transaction()?;
        if !has_column(&transaction, "fix_yesterday_items", "check_note")? {
            transaction
                .execute_batch("ALTER TABLE fix_yesterday_items ADD COLUMN check_note TEXT;")?;
        }
        transaction.pragma_update(None, "user_version", 50)?;
        transaction.commit()?;
    }
    if version < 51 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS notion_connection (
                id INTEGER PRIMARY KEY CHECK(id = 1),
                folder_page_id TEXT NOT NULL,
                folder_title TEXT NOT NULL,
                workspace_name TEXT NOT NULL,
                mistakes_source_id TEXT,
                phrases_source_id TEXT,
                talks_source_id TEXT,
                profile_page_id TEXT,
                last_synced_at INTEGER,
                last_error TEXT
            );
            CREATE TABLE IF NOT EXISTS notion_rows (
                kind TEXT NOT NULL,
                key TEXT NOT NULL,
                page_id TEXT NOT NULL,
                fingerprint TEXT NOT NULL,
                PRIMARY KEY(kind, key)
            );
            CREATE TABLE IF NOT EXISTS installation (
                id INTEGER PRIMARY KEY CHECK(id = 1),
                installation_id TEXT NOT NULL
            );
            INSERT OR IGNORE INTO installation (id, installation_id)
            VALUES (1, lower(hex(randomblob(16))));",
        )?;
        transaction.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        transaction.commit()?;
    }
    Ok(())
}

fn has_column(connection: &Connection, table: &str, column: &str) -> rusqlite::Result<bool> {
    connection
        .prepare(&format!("PRAGMA table_info({table})"))?
        .query_map([], |row| row.get::<_, String>(1))?
        .try_fold(false, |found, name| Ok(found || name? == column))
}
