use super::drill_service::DrillService;
use super::drill_worker::DrillWorker;
use crate::conversation::SessionStore;
use crate::phrase_drill::domain::run::{DrillState, DrillStep};
use crate::phrase_drill::domain::view::{NextDrillStep, PhraseDrillView};
use crate::phrase_drill::error::{DrillProviderError, PhraseDrillError};
use crate::phrase_drill::infra::SessionDrillStore;
use crate::phrase_drill::test_support::*;
use std::sync::atomic::Ordering;
use std::sync::Arc;

struct Fixture {
    sessions: SessionStore,
    worker: DrillWorker,
    service: DrillService,
    kicks: Arc<CountingKick>,
    notifier: Arc<RecordingNotifier>,
    clock: Arc<FixedClock>,
    translator: Arc<FakeTranslator>,
}

fn fixture(replies: Vec<Reply>) -> Fixture {
    fixture_translating(replies, FakeTranslator::into("ru"))
}

fn fixture_translating(replies: Vec<Reply>, translator: FakeTranslator) -> Fixture {
    let sessions = SessionStore::default();
    let store = Arc::new(SessionDrillStore::new(sessions.clone()));
    let clock = Arc::new(FixedClock::at(NOW));
    let notifier = Arc::new(RecordingNotifier::default());
    let kicks = Arc::new(CountingKick::default());
    let worker = DrillWorker::new(
        store.clone(),
        Arc::new(ScriptedProvider::with(replies)),
        notifier.clone(),
        clock.clone(),
    );
    let translator = Arc::new(translator);
    let service = DrillService::new(
        store,
        kicks.clone(),
        notifier.clone(),
        clock.clone(),
        translator.clone(),
    );
    Fixture {
        sessions,
        worker,
        service,
        kicks,
        notifier,
        clock,
        translator,
    }
}

fn ready_session(f: &Fixture, phrases: &[&str]) -> u64 {
    let seeded = seed_session(&f.sessions, NOW - DAY, true, phrases);
    f.worker.run_batch().unwrap();
    seeded.session_id
}

fn next(item: u32, step: DrillStep, try_number: u8) -> Option<NextDrillStep> {
    Some(NextDrillStep {
        item,
        step,
        try_number,
    })
}

#[test]
fn a_session_without_rows_is_preparing_and_kicks_the_worker() {
    let f = fixture(vec![]);
    let seeded = seed_session(&f.sessions, NOW - DAY, true, &["stand out"]);

    let view = f.service.start(Some(seeded.session_id)).unwrap();

    assert_eq!(view.state, DrillState::Preparing);
    assert!(view.items.is_empty());
    assert_eq!(f.kicks.0.load(Ordering::SeqCst), 1);
}

#[test]
fn a_session_without_phrases_is_empty() {
    let f = fixture(vec![]);
    let seeded = seed_session(&f.sessions, NOW - DAY, true, &[]);
    let view = f.service.start(Some(seeded.session_id)).unwrap();
    assert_eq!(view.state, DrillState::Empty);
    assert_eq!(f.kicks.0.load(Ordering::SeqCst), 0);
}

#[test]
fn starting_without_a_session_picks_the_latest_with_ready_drills() {
    let f = fixture(vec![batch_for(&["stand out"]), batch_for(&["get by"])]);
    let older = ready_session(&f, &["stand out"]);
    let newer = ready_session(&f, &["get by"]);

    let view = f.service.start(None).unwrap();

    assert_eq!(view.session_id, Some(newer));
    assert_ne!(view.session_id, Some(older));
    assert_eq!(view.items[0].phrase, "get by");
    assert_eq!(view.next, next(0, DrillStep::Learn, 1));
}

#[test]
fn starting_without_a_session_is_empty_when_nothing_is_ready_or_left_to_do() {
    let f = fixture(vec![Err(DrillProviderError::Failed)]);
    assert_eq!(f.service.start(None).unwrap().state, DrillState::Empty);
    seed_session(&f.sessions, NOW - DAY, true, &["stand out"]);
    f.worker.run_batch().unwrap();
    let view = f.service.start(None).unwrap();
    assert_eq!(view.state, DrillState::Empty);
    assert_eq!(view.session_id, None);
}

#[test]
fn a_finished_run_is_not_offered_again() {
    let f = fixture(vec![batch_for(&["stand out"])]);
    let id = ready_session(&f, &["stand out"]);
    answer_clean(&f, id);
    assert_eq!(f.service.start(None).unwrap().state, DrillState::Empty);
    let view = f.service.start(Some(id)).unwrap();
    assert_eq!(view.state, DrillState::Ready);
    assert_eq!(view.next, None);
}

fn answer_clean(f: &Fixture, id: u64) {
    f.service.answer(id, 0, DrillStep::Learn, 1, "").unwrap();
    f.service
        .answer(id, 0, DrillStep::Fill, 1, "stand out")
        .unwrap();
    f.service
        .answer(id, 0, DrillStep::Say, 1, "I want to stand out")
        .unwrap();
}

#[test]
fn a_failed_session_offers_a_retry_that_prepares_it_again() {
    let f = fixture(vec![
        Err(DrillProviderError::Failed),
        batch_for(&["stand out"]),
    ]);
    let id = ready_session(&f, &["stand out"]);
    assert_eq!(f.service.start(Some(id)).unwrap().state, DrillState::Failed);

    let view = f.service.retry(id).unwrap();

    assert_eq!(view.state, DrillState::Preparing);
    assert_eq!(f.kicks.0.load(Ordering::SeqCst), 2);
    assert!(f.notifier.events().contains(&(id, DrillState::Preparing)));
    f.worker.run_batch().unwrap();
    assert_eq!(f.service.start(Some(id)).unwrap().state, DrillState::Ready);
}

#[test]
fn retrying_a_session_with_nothing_failed_changes_nothing() {
    let f = fixture(vec![batch_for(&["stand out"])]);
    let id = ready_session(&f, &["stand out"]);
    let kicks = f.kicks.0.load(Ordering::SeqCst);
    assert_eq!(f.service.retry(id).unwrap().state, DrillState::Ready);
    assert_eq!(f.kicks.0.load(Ordering::SeqCst), kicks);
}

#[test]
fn only_the_next_step_is_accepted() {
    let f = fixture(vec![batch_for(&["stand out", "get by"])]);
    let id = ready_session(&f, &["stand out", "get by"]);

    for (item, step, try_number) in [
        (0, DrillStep::Fill, 1),
        (1, DrillStep::Learn, 1),
        (0, DrillStep::Learn, 2),
    ] {
        assert!(matches!(
            f.service.answer(id, item, step, try_number, "stand out"),
            Err(PhraseDrillError::NotNextStep)
        ));
    }
    let learned = f.service.answer(id, 0, DrillStep::Learn, 1, "").unwrap();
    assert!(learned.passed);
    assert_eq!(learned.expected, None);
    assert_eq!(learned.next, next(0, DrillStep::Fill, 1));
    assert!(matches!(
        f.service.answer(id, 0, DrillStep::Learn, 1, ""),
        Err(PhraseDrillError::NotNextStep)
    ));
}

#[test]
fn empty_and_overlong_answers_are_rejected_without_using_the_step() {
    let f = fixture(vec![batch_for(&["stand out"])]);
    let id = ready_session(&f, &["stand out"]);
    f.service.answer(id, 0, DrillStep::Learn, 1, "").unwrap();

    for bad in ["  ".to_string(), "-".to_string(), "x".repeat(401)] {
        assert!(matches!(
            f.service.answer(id, 0, DrillStep::Fill, 1, &bad),
            Err(PhraseDrillError::InvalidAnswer)
        ));
    }
    assert!(
        f.service
            .answer(id, 0, DrillStep::Fill, 1, "stand out")
            .unwrap()
            .passed
    );
}

#[test]
fn a_miss_shows_what_was_missing_and_comes_back_once_at_the_end() {
    let f = fixture(vec![batch_for(&["stand out", "get by"])]);
    let id = ready_session(&f, &["stand out", "get by"]);
    f.service.answer(id, 0, DrillStep::Learn, 1, "").unwrap();

    let miss = f
        .service
        .answer(id, 0, DrillStep::Fill, 1, "stand up")
        .unwrap();
    assert!(!miss.passed);
    assert!(miss.comes_back);
    assert_eq!(miss.expected.as_deref(), Some("stand out"));
    assert_eq!(miss.diff.len(), 3);

    let say = f
        .service
        .answer(id, 0, DrillStep::Say, 1, "I like to stand")
        .unwrap();
    assert!(!say.passed);
    assert!(say.comes_back);
    assert_eq!(say.heard.as_deref(), Some("I like to stand"));
    assert_eq!(say.words.len(), 2);
    assert!(say.words[0].said && !say.words[1].said);

    f.service.answer(id, 1, DrillStep::Learn, 1, "").unwrap();
    f.service
        .answer(id, 1, DrillStep::Fill, 1, "get by")
        .unwrap();
    let last_first_pass = f
        .service
        .answer(id, 1, DrillStep::Say, 1, "we get by")
        .unwrap();
    assert_eq!(last_first_pass.next, next(0, DrillStep::Fill, 2));

    let again = f
        .service
        .answer(id, 0, DrillStep::Fill, 2, "stand out")
        .unwrap();
    assert!(again.passed);
    assert!(!again.comes_back);
    assert_eq!(again.next, next(0, DrillStep::Say, 2));

    let second_miss = f
        .service
        .answer(id, 0, DrillStep::Say, 2, "still no")
        .unwrap();
    assert!(!second_miss.passed);
    assert!(!second_miss.comes_back);
    assert_eq!(second_miss.next, None);

    let view = f.service.start(Some(id)).unwrap();
    assert_eq!(view.items[0].first_try, Some(false));
    assert_eq!(view.items[1].first_try, Some(true));
    assert_eq!(view.attempts.len(), 8);
}

#[test]
fn reopening_resumes_exactly_where_the_run_stopped() {
    let f = fixture(vec![batch_for(&["stand out", "get by"])]);
    let id = ready_session(&f, &["stand out", "get by"]);
    f.service.answer(id, 0, DrillStep::Learn, 1, "").unwrap();
    f.service
        .answer(id, 0, DrillStep::Fill, 1, "wrong")
        .unwrap();
    f.service
        .answer(id, 0, DrillStep::Say, 1, "stand out")
        .unwrap();
    f.service.answer(id, 1, DrillStep::Learn, 1, "").unwrap();

    let reopened = DrillService::new(
        Arc::new(SessionDrillStore::new(f.sessions.clone())),
        f.kicks.clone(),
        f.notifier.clone(),
        f.clock.clone(),
        f.translator.clone(),
    );
    let view: PhraseDrillView = reopened.start(None).unwrap();

    assert_eq!(view.session_id, Some(id));
    assert_eq!(view.next, next(1, DrillStep::Fill, 1));
    assert_eq!(view.attempts.len(), 4);
}

#[test]
fn a_drill_that_becomes_ready_mid_run_does_not_change_the_items() {
    let f = fixture(vec![
        Err(DrillProviderError::Failed),
        batch_for(&["stand out"]),
    ]);
    let id = ready_session(&f, &["stand out"]);
    f.service.retry(id).unwrap();
    f.worker.run_batch().unwrap();
    f.service.answer(id, 0, DrillStep::Learn, 1, "").unwrap();

    f.clock.0.fetch_add(1_000, Ordering::SeqCst);
    f.sessions
        .with_connection(|connection| {
            connection.execute(
                "INSERT INTO phrase_drills (session_id, phrase_key, position, phrase, status, content_json, updated_at)
                 VALUES (?1, 'late', 5, 'late', 'ready', ?2, ?3)",
                rusqlite::params![
                    i64::try_from(id).unwrap(),
                    serde_json::to_string(&good_content()).unwrap(),
                    NOW + 5_000
                ],
            )
        })
        .unwrap();

    assert_eq!(f.service.start(Some(id)).unwrap().items.len(), 1);
}

#[test]
fn a_phrase_is_translated_once_with_its_first_example_and_then_read_from_the_cache() {
    let f = fixture(vec![batch_for(&["stand out", "get by"])]);
    let id = ready_session(&f, &["stand out", "get by"]);

    let first = f.service.translate(id, 1).unwrap();
    let again = f.service.translate(id, 1).unwrap();

    assert_eq!(first.translation, "ru: get by");
    assert_eq!(first.native_language, "ru");
    assert_eq!(again, first);
    assert_eq!(f.translator.call_count(), 1);
    let calls = f.translator.calls.lock().unwrap();
    assert_eq!(calls[0].0, "get by");
    assert_eq!(calls[0].1, "My boss said get by is useful.");
}

#[test]
fn a_new_native_language_translates_the_phrase_again() {
    let f = fixture(vec![batch_for(&["stand out"])]);
    let id = ready_session(&f, &["stand out"]);
    f.service.translate(id, 0).unwrap();

    *f.translator.language.lock().unwrap() = "uk".to_string();
    let translated = f.service.translate(id, 0).unwrap();

    assert_eq!(translated.translation, "uk: stand out");
    assert_eq!(f.translator.call_count(), 2);
}

#[test]
fn a_failed_or_unknown_translation_is_an_error() {
    let f = fixture_translating(vec![batch_for(&["stand out"])], FakeTranslator::failing());
    let id = ready_session(&f, &["stand out"]);

    assert!(matches!(
        f.service.translate(id, 0),
        Err(PhraseDrillError::Translation(_))
    ));
    assert!(matches!(
        f.service.translate(id, 3),
        Err(PhraseDrillError::NotFound)
    ));
}
