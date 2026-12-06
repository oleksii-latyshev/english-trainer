use super::drill_worker::{BatchOutcome, DrillWorker};
use crate::conversation::SessionStore;
use crate::phrase_drill::domain::content::{RawBatch, RawDrill};
use crate::phrase_drill::domain::run::DrillState;
use crate::phrase_drill::error::DrillProviderError;
use crate::phrase_drill::infra::SessionDrillStore;
use crate::phrase_drill::test_support::*;
use std::sync::Arc;

struct Fixture {
    sessions: SessionStore,
    provider: Arc<ScriptedProvider>,
    notifier: Arc<RecordingNotifier>,
    worker: DrillWorker,
}

fn fixture(replies: Vec<Reply>) -> Fixture {
    let sessions = SessionStore::default();
    let provider = Arc::new(ScriptedProvider::with(replies));
    let notifier = Arc::new(RecordingNotifier::default());
    let worker = DrillWorker::new(
        Arc::new(SessionDrillStore::new(sessions.clone())),
        provider.clone(),
        notifier.clone(),
        Arc::new(FixedClock::at(NOW)),
    );
    Fixture {
        sessions,
        provider,
        notifier,
        worker,
    }
}

fn status(fixture: &Fixture, session_id: u64, key: &str) -> Option<String> {
    drill_status(&fixture.sessions, session_id, key)
}

#[test]
fn a_finished_session_gets_ready_drills_for_all_its_phrases_in_one_call() {
    let f = fixture(vec![batch_for(&["stand out", "get by"])]);
    let seeded = seed_session(&f.sessions, NOW - DAY, true, &["stand out", "get by"]);

    assert_eq!(f.worker.run_batch().unwrap(), BatchOutcome::Processed);

    assert_eq!(
        status(&f, seeded.session_id, "stand out").as_deref(),
        Some("ready")
    );
    assert_eq!(
        status(&f, seeded.session_id, "get by").as_deref(),
        Some("ready")
    );
    assert_eq!(f.provider.call_count(), 1);
    let asked = f.provider.requests.lock().unwrap()[0].clone();
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[0].said.as_deref(), Some("very good"));
    assert_eq!(
        f.notifier.events(),
        [(seeded.session_id, DrillState::Ready)]
    );
    assert_eq!(f.worker.run_batch().unwrap(), BatchOutcome::Idle);
}

#[test]
fn a_phrase_the_reply_misses_or_breaks_fails_alone() {
    let broken = RawDrill {
        question: "How do you get by?".into(),
        ..drill_for("get by")
    };
    let reply = Ok(RawBatch {
        drills: vec![drill_for("stand out"), broken],
    });
    let f = fixture(vec![reply]);
    let seeded = seed_session(&f.sessions, NOW - DAY, true, &["stand out", "get by"]);

    f.worker.run_batch().unwrap();

    assert_eq!(
        status(&f, seeded.session_id, "stand out").as_deref(),
        Some("ready")
    );
    assert_eq!(
        status(&f, seeded.session_id, "get by").as_deref(),
        Some("failed")
    );
    assert_eq!(
        f.notifier.events(),
        [(seeded.session_id, DrillState::Ready)]
    );
}

#[test]
fn a_failed_call_marks_every_phrase_failed_and_is_not_retried_by_itself() {
    let f = fixture(vec![Err(DrillProviderError::Failed)]);
    let seeded = seed_session(&f.sessions, NOW - DAY, true, &["stand out", "get by"]);

    assert_eq!(f.worker.run_batch().unwrap(), BatchOutcome::Processed);

    assert_eq!(
        status(&f, seeded.session_id, "stand out").as_deref(),
        Some("failed")
    );
    assert_eq!(
        status(&f, seeded.session_id, "get by").as_deref(),
        Some("failed")
    );
    assert_eq!(
        f.notifier.events(),
        [(seeded.session_id, DrillState::Failed)]
    );
    assert_eq!(f.worker.run_batch().unwrap(), BatchOutcome::Idle);
    assert_eq!(f.provider.call_count(), 1);
}

#[test]
fn an_exhausted_quota_pauses_and_leaves_the_session_for_later() {
    let f = fixture(vec![
        Err(DrillProviderError::QuotaExhausted),
        batch_for(&["stand out"]),
    ]);
    let seeded = seed_session(&f.sessions, NOW - DAY, true, &["stand out"]);

    assert_eq!(f.worker.run_batch().unwrap(), BatchOutcome::QuotaPaused);
    assert_eq!(status(&f, seeded.session_id, "stand out"), None);
    assert!(f.notifier.events().is_empty());

    assert_eq!(f.worker.run_batch().unwrap(), BatchOutcome::Processed);
    assert_eq!(
        status(&f, seeded.session_id, "stand out").as_deref(),
        Some("ready")
    );
}

#[test]
fn open_unsettled_old_and_phraseless_sessions_are_left_alone() {
    let f = fixture(vec![batch_for(&["stand out"])]);
    seed_session(&f.sessions, NOW - DAY, false, &["stand out"]);
    seed_session(&f.sessions, NOW - 15 * DAY, true, &["stand out"]);
    seed_session(&f.sessions, NOW - DAY, true, &[]);
    let waiting = seed_session(&f.sessions, NOW - DAY, true, &["stand out"]);
    f.sessions
        .with_connection(|connection| {
            connection.execute(
                "INSERT INTO turns (session_id, sequence, user_transcript, assistant_reply, assistant_question, created_at)
                 VALUES (?1, 2, 'More.', 'Reply.', 'Next?', 0)",
                [i64::try_from(waiting.session_id).unwrap()],
            )
        })
        .unwrap();

    assert_eq!(f.worker.run_batch().unwrap(), BatchOutcome::Idle);
    assert_eq!(f.provider.call_count(), 0);
}

#[test]
fn a_pending_row_is_prepared_again_without_touching_ready_ones() {
    let f = fixture(vec![
        batch_for(&["stand out", "get by"]),
        batch_for(&["get by"]),
    ]);
    let seeded = seed_session(&f.sessions, NOW - DAY, true, &["stand out", "get by"]);
    f.worker.run_batch().unwrap();
    f.sessions
        .with_connection(|connection| {
            connection.execute(
                "UPDATE phrase_drills SET status = 'pending', content_json = NULL
                 WHERE phrase_key = 'get by'",
                [],
            )
        })
        .unwrap();

    assert_eq!(f.worker.run_batch().unwrap(), BatchOutcome::Processed);

    let asked = f.provider.requests.lock().unwrap()[1].clone();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].key, "get by");
    assert_eq!(
        status(&f, seeded.session_id, "get by").as_deref(),
        Some("ready")
    );
}
