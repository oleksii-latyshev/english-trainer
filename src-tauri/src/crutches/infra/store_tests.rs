use super::SessionCrutchStore;
use crate::conversation::SessionStore;
use crate::crutches::domain::shape::ShapeSource;
use crate::crutches::domain::verdict::Verdict;
use crate::crutches::domain::view::{
    AnswerShape, ShapeLine, ShapePartKind, ShapeRating, ShapeStatus,
};
use crate::crutches::ports::{CrutchStore, NewTarget};
use crate::crutches::test_support::{filler, seed_session, NOW};

fn store() -> (SessionStore, SessionCrutchStore) {
    let sessions = SessionStore::default();
    (sessions.clone(), SessionCrutchStore::new(sessions))
}

fn answers(text: &str) -> Vec<String> {
    vec![text.to_string(), filler(3)]
}

fn new_target(phrase: &str, from_session_id: u64) -> NewTarget {
    NewTarget {
        phrase: phrase.into(),
        from_session_id,
        original_example: format!("I say {phrase} often"),
        corrected_example: "I say it better often".into(),
        explanation: "Why.".into(),
    }
}

fn verdict(phrase: &str) -> Verdict {
    Verdict {
        phrase: phrase.into(),
        is_crutch: true,
        why: "Why.".into(),
        situation: "When.".into(),
        replacements: vec!["one".into(), "two".into()],
        calque: None,
    }
}

#[test]
fn only_finished_conversations_come_back_oldest_first() {
    let (sessions, store) = store();
    let first = seed_session(&sessions, &answers("first"), "conversation", false, true);
    seed_session(&sessions, &answers("open"), "conversation", false, false);
    seed_session(&sessions, &answers("drill"), "conversation", true, true);
    seed_session(&sessions, &answers("retold"), "retelling", false, true);
    let last = seed_session(&sessions, &answers("last"), "conversation", false, true);

    let found = store.conversations(u64::MAX).unwrap();

    assert_eq!(
        found.iter().map(|c| c.session_id).collect::<Vec<_>>(),
        [first, last]
    );
    assert_eq!(found[0].answers[0], "first");
    assert_eq!(found[0].answers.len(), 2);
}

#[test]
fn the_last_thirty_up_to_a_conversation_are_read() {
    let (sessions, store) = store();
    let ids: Vec<u64> = (0..35)
        .map(|_| seed_session(&sessions, &answers("said"), "conversation", false, true))
        .collect();

    let latest = store.conversations(u64::MAX).unwrap();
    let earlier = store.conversations(ids[9]).unwrap();

    assert_eq!(latest.len(), 30);
    assert_eq!(latest[0].session_id, ids[5]);
    assert_eq!(earlier.len(), 10);
    assert_eq!(earlier.last().map(|c| c.session_id), Some(ids[9]));
}

#[test]
fn verdicts_are_kept_once_per_phrase() {
    let (_, store) = store();
    store.save_verdicts(&[verdict("a b c")], NOW).unwrap();
    let mut changed = verdict("a b c");
    changed.why = "Other.".into();
    store
        .save_verdicts(&[changed, verdict("d e f")], NOW)
        .unwrap();

    let saved = store.verdicts().unwrap();

    assert_eq!(saved.len(), 2);
    assert_eq!(saved[0], verdict("a b c"));
    assert_eq!(saved[0].replacements, ["one", "two"]);
}

#[test]
fn a_calque_source_and_the_native_language_are_read_back() {
    let (_, store) = store();
    let mut calque = verdict("most part of");
    calque.calque = Some(crate::learning::calque::CalqueSource {
        phrase: "большая часть".into(),
        language: "ru".into(),
    });
    store.save_verdicts(&[calque.clone()], NOW).unwrap();

    assert_eq!(store.verdicts().unwrap(), [calque]);
    assert_eq!(store.native_language().unwrap(), "ru");
}

#[test]
fn starting_a_target_adds_the_mistake_and_remembers_when_and_where() {
    let (sessions, store) = store();
    let session = seed_session(&sessions, &answers("x"), "conversation", false, true);

    store
        .start_target(&new_target("a b c", session), NOW)
        .unwrap();

    let targets = store.targets().unwrap();
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].phrase, "a b c");
    assert_eq!(targets[0].from_session_id, session);
    assert_eq!(targets[0].done_session_id, None);
    assert_eq!(targets[0].done_at, None);
    assert_eq!(targets[0].since.len(), 10);
    let (status, next_review_at, last_seen_at): (String, i64, i64) = sessions
        .with_connection(|connection| {
            connection.query_row(
                "SELECT status, next_review_at, last_seen_at FROM mistakes WHERE id = ?1",
                [i64::try_from(targets[0].mistake_id.unwrap()).unwrap()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
        })
        .unwrap();
    assert_eq!(
        (status.as_str(), next_review_at, last_seen_at),
        ("new", NOW, NOW)
    );
}

#[test]
fn completing_a_target_fixes_its_mistake_and_frees_the_slot() {
    let (sessions, store) = store();
    store.start_target(&new_target("a b c", 1), NOW).unwrap();
    let id = store.targets().unwrap()[0].id;

    store.complete_target(id, 7, NOW + 5).unwrap();

    let done = &store.targets().unwrap()[0];
    assert_eq!(done.done_session_id, Some(7));
    assert_eq!(done.done_at, Some(NOW + 5));
    let fixed_at: Option<i64> = sessions
        .with_connection(|connection| {
            connection.query_row(
                "SELECT fixed_at FROM mistakes WHERE normalized_key = 'crutch:a b c'",
                [],
                |row| row.get(0),
            )
        })
        .unwrap();
    assert_eq!(fixed_at, Some(NOW + 5));
    store.start_target(&new_target("d e f", 7), NOW).unwrap();
    assert_eq!(store.targets().unwrap().len(), 2);
}

#[test]
fn only_one_target_is_active_and_a_phrase_is_targeted_once() {
    let (_, store) = store();
    store.start_target(&new_target("a b c", 1), NOW).unwrap();

    assert!(store.start_target(&new_target("d e f", 2), NOW).is_err());
    let id = store.targets().unwrap()[0].id;
    store.complete_target(id, 3, NOW).unwrap();
    assert!(store.start_target(&new_target("a b c", 4), NOW).is_err());
    assert_eq!(store.targets().unwrap().len(), 1);
}

#[test]
fn a_failed_start_leaves_no_mistake_behind() {
    let (sessions, store) = store();
    store.start_target(&new_target("a b c", 1), NOW).unwrap();

    assert!(store.start_target(&new_target("d e f", 2), NOW).is_err());

    let rows: i64 = sessions
        .with_connection(|connection| {
            connection.query_row("SELECT COUNT(*) FROM mistakes", [], |row| row.get(0))
        })
        .unwrap();
    assert_eq!(rows, 1);
}

fn shape(sequence: u32) -> AnswerShape {
    let parts = [
        ShapePartKind::Point,
        ShapePartKind::Reason,
        ShapePartKind::Example,
        ShapePartKind::WrapUp,
    ];
    AnswerShape {
        sequence,
        question: "Why?".into(),
        answer: "Because.".into(),
        ratings: parts
            .iter()
            .map(|part| ShapeRating {
                part: *part,
                status: ShapeStatus::Weak,
            })
            .collect(),
        summary: "You can add an example.".into(),
        reshaped: parts
            .iter()
            .map(|part| ShapeLine {
                part: *part,
                text: "Text.".into(),
            })
            .collect(),
    }
}

#[test]
fn connector_targets_start_complete_and_keep_one_active_and_each_word_once() {
    let (_, store) = store();

    store.start_connector_target("however", 4, NOW).unwrap();
    assert!(store.start_connector_target("instead", 5, NOW).is_err());
    let active = store.connector_targets().unwrap();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].phrase, "however");
    assert_eq!(active[0].mistake_id, None);
    assert_eq!(active[0].from_session_id, 4);
    assert_eq!(active[0].done_at, None);

    store
        .complete_connector_target(active[0].id, 9, NOW)
        .unwrap();
    let done = store.connector_targets().unwrap();
    assert_eq!(done[0].done_session_id, Some(9));
    assert_eq!(done[0].done_at, Some(NOW));

    assert!(store.start_connector_target("however", 10, NOW).is_err());
    store.start_connector_target("instead", 10, NOW).unwrap();
    assert_eq!(store.connector_targets().unwrap().len(), 2);
}

#[test]
fn shape_sources_pair_each_answer_with_the_question_that_came_before_it() {
    let (sessions, store) = store();
    let id = seed_session(
        &sessions,
        &["first answer".to_string(), "second answer".to_string()],
        "conversation",
        false,
        true,
    );
    seed_session(&sessions, &answers("other"), "conversation", false, true);

    let sources = store.shape_sources(id).unwrap();

    assert_eq!(
        sources,
        [
            ShapeSource {
                sequence: 1,
                question: "Q?".into(),
                answer: "first answer".into()
            },
            ShapeSource {
                sequence: 2,
                question: "Question 1?".into(),
                answer: "second answer".into()
            },
        ]
    );
}

#[test]
fn turns_without_an_answer_are_not_shape_sources() {
    let (sessions, store) = store();
    let id = seed_session(
        &sessions,
        &["  ".to_string(), "said it".to_string()],
        "conversation",
        false,
        true,
    );

    let sources = store.shape_sources(id).unwrap();

    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].sequence, 2);
}

#[test]
fn an_answer_shape_is_saved_once_and_read_back_whole() {
    let (sessions, store) = store();
    let id = seed_session(&sessions, &answers("said"), "conversation", false, true);
    assert_eq!(store.answer_shape(id).unwrap(), None);

    store.save_answer_shape(id, &shape(1), NOW).unwrap();
    store.save_answer_shape(id, &shape(2), NOW).unwrap();

    assert_eq!(store.answer_shape(id).unwrap(), Some(shape(1)));
}
