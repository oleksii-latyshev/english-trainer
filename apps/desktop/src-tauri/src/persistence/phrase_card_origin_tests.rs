use super::SessionDatabase;
use crate::conversation::StoredTurn;
use crate::learning::{PhraseCardOrigin, PhraseOrigin};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_PATH: AtomicUsize = AtomicUsize::new(0);

fn database_path() -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "english-trainer-card-origins-{}-{}.sqlite3",
        std::process::id(),
        NEXT_PATH.fetch_add(1, Ordering::Relaxed)
    ))
}

fn card(id: i64, phrase: &str, session: Option<i64>, created_at: i64) -> String {
    let session_id = session.map_or("NULL".to_string(), |id| id.to_string());
    let sequence = session.map_or("NULL", |_| "1");
    format!(
        "INSERT INTO phrase_cards (id, phrase, normalized_phrase, meaning_or_note, session_id, sequence, created_at, next_review_at)
         VALUES ({id}, '{phrase}', '{phrase}', 'A meaning.', {session_id}, {sequence}, {created_at}, {created_at});"
    )
}

fn lesson_item(day: &str, position: i64, phrase: &str, card_id: Option<i64>, at: i64) -> String {
    let card_id = card_id.map_or("NULL".to_string(), |id| id.to_string());
    format!(
        "INSERT INTO daily_phrase_items (day, position, phrase, normalized_phrase, source, item_json, card_id, created_at)
         VALUES ('{day}', {position}, '{phrase}', '{phrase}', 'mistake', '{{}}', {card_id}, {at});"
    )
}

fn version_45_with_real_shaped_memory(path: &std::path::Path) {
    let mut db = SessionDatabase::open(path).unwrap();
    let session = db.create_session("What did you do at work?").unwrap();
    db.save_turn(
        session,
        1,
        &StoredTurn {
            learner: "I was dealing with a bottleneck".into(),
            assistant_reply: "Sounds busy.".into(),
            assistant_question: "What happened next?".into(),
            answered_by: None,
        },
    )
    .unwrap();
    let session = i64::try_from(session).unwrap();
    let mut batch = vec![
        card(12, "bottleneck", Some(session), 1_000),
        card(21, "ballpark figure", None, 2_000),
    ];
    let lesson_days = [("2026-12-15", 34, 15_000), ("2026-12-16", 38, 16_000)];
    for (day, first_card, at) in lesson_days {
        for position in 0..4 {
            let id = first_card + position;
            let phrase = format!("phrase {id}");
            let session = (id == 38).then_some(session);
            batch.push(card(id, &phrase, session, at));
            batch.push(lesson_item(day, position, &phrase, Some(id), at));
        }
    }
    batch.push(card(42, "keep track of", None, 17_000));
    batch.push(lesson_item("2026-12-17", 0, "keep track of", None, 17_000));
    batch.push(lesson_item("2026-12-17", 1, "phrase 34", Some(34), 17_000));
    batch.push(
        "DROP TABLE phrase_card_origins;
         ALTER TABLE phrase_cards DROP COLUMN translation;
         ALTER TABLE phrase_cards DROP COLUMN translation_language;
         PRAGMA user_version = 45;"
            .to_string(),
    );
    db.connection().execute_batch(&batch.join("\n")).unwrap();
}

fn origins_of(db: &SessionDatabase, card_id: u64) -> Vec<PhraseCardOrigin> {
    db.get_learning_memory()
        .unwrap()
        .phrase_cards
        .into_iter()
        .find(|card| card.id == card_id)
        .unwrap()
        .origins
}

fn lesson(day: &str, added_at: i64) -> PhraseCardOrigin {
    PhraseCardOrigin {
        origin: PhraseOrigin::PhraseOfTheDay,
        lesson_day: Some(day.into()),
        added_at,
    }
}

fn debrief(added_at: i64) -> PhraseCardOrigin {
    PhraseCardOrigin {
        origin: PhraseOrigin::Debrief,
        lesson_day: None,
        added_at,
    }
}

#[test]
fn the_migration_finds_the_lesson_day_of_every_phrase_of_the_day() {
    let path = database_path();
    version_45_with_real_shaped_memory(&path);
    let db = SessionDatabase::open(&path).unwrap();

    for id in 35..=37 {
        assert_eq!(origins_of(&db, id), [lesson("2026-12-15", 15_000)]);
    }
    for id in 39..=41 {
        assert_eq!(origins_of(&db, id), [lesson("2026-12-16", 16_000)]);
    }
    assert_eq!(origins_of(&db, 34), [lesson("2026-12-15", 15_000)]);
    assert_eq!(origins_of(&db, 42), [lesson("2026-12-17", 17_000)]);
    drop(db);
    let _ = std::fs::remove_file(path);
}

#[test]
fn the_migration_keeps_both_origins_and_leaves_unknown_cards_without_one() {
    let path = database_path();
    version_45_with_real_shaped_memory(&path);
    let db = SessionDatabase::open(&path).unwrap();

    assert_eq!(origins_of(&db, 12), [debrief(1_000)]);
    assert_eq!(
        origins_of(&db, 38),
        [debrief(16_000), lesson("2026-12-16", 16_000)]
    );
    assert!(origins_of(&db, 21).is_empty());
    let memory = db.get_learning_memory().unwrap();
    assert_eq!(memory.phrase_cards.len(), 11);
    assert!(memory
        .phrase_cards
        .iter()
        .all(|card| card.translation.is_none()));
    drop(db);
    let reopened = SessionDatabase::open(&path).unwrap();
    assert_eq!(origins_of(&reopened, 38).len(), 2);
    drop(reopened);
    let _ = std::fs::remove_file(path);
}

#[test]
fn deleting_a_card_removes_its_origins() {
    let path = database_path();
    version_45_with_real_shaped_memory(&path);
    let mut db = SessionDatabase::open(&path).unwrap();
    assert!(crate::learning::infra::sqlite::delete_phrase_card(db.connection_mut(), 38).unwrap());
    let left: i64 = db
        .connection()
        .query_row(
            "SELECT COUNT(*) FROM phrase_card_origins WHERE card_id = 38",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(left, 0);
    drop(db);
    let _ = std::fs::remove_file(path);
}
