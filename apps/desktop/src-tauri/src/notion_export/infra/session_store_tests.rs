use super::*;

fn open(name: &str) -> (SessionExportStore, std::path::PathBuf) {
    let path = std::env::temp_dir().join(format!(
        "english-trainer-notion-store-{name}-{}.sqlite3",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    let store = SessionExportStore::new(SessionStore::open(&path).unwrap());
    (store, path)
}

#[test]
fn a_snapshot_reads_ended_talks_their_mistakes_and_the_question_answered() {
    let (store, path) = open("snapshot");
    store
        .run(|connection| {
            connection.execute_batch(
                "INSERT INTO sessions (id, mode, scenario, started_at, ended_at, opening_question, topic_label, active_duration_ms)
                 VALUES (1, 'conversation', 'free_conversation', 1000, 2000, 'How are you?', 'Daily life', 120000),
                        (2, 'conversation', 'free_conversation', 1000, 2000, 'Empty?', 'Daily life', 0);
                 INSERT INTO turns (session_id, sequence, user_transcript, assistant_reply, assistant_question, created_at, answer_duration_ms)
                 VALUES (1, 1, 'I am fine thanks', 'Good.', 'What does he do?', 1000, 10000),
                        (1, 2, 'He go', 'Right.', 'And then?', 1100, 10000);
                 INSERT INTO mistakes (id, normalized_key, category, original_example, corrected_example, explanation, last_seen_at, next_review_at)
                 VALUES (1, 'he go', 'grammar', 'He go', 'He goes', 'Add -s.', 1100, 2000);
                 INSERT INTO mistake_occurrences (mistake_id, session_id, sequence, created_at)
                 VALUES (1, 1, 2, 1100);",
            )
        })
        .unwrap();
    let (data, profile) = store.snapshot().unwrap();
    assert_eq!(data.talks.len(), 1);
    assert_eq!(data.talks[0].answers, 2);
    assert_eq!(data.talks[0].words_per_minute, Some(18));
    assert_eq!(data.talks[0].corrections.len(), 1);
    assert_eq!(data.mistakes[0].question, "What does he do?");
    assert_eq!(data.mistakes[0].answer, "He go");
    assert_eq!(profile.talks, 1);
    drop(store);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn the_installation_id_survives_disconnecting() {
    let (store, path) = open("installation");
    let id = store.installation_id().unwrap();
    assert_eq!(id.len(), 32);
    store
        .save_connection(&NotionConnection::new(
            "f".into(),
            "English".into(),
            "W".into(),
        ))
        .unwrap();
    store.clear().unwrap();
    assert_eq!(store.connection().unwrap(), None);
    assert_eq!(store.installation_id().unwrap(), id);
    drop(store);
    std::fs::remove_file(path).unwrap();
}
