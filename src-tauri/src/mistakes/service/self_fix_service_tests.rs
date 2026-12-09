use super::SelfFixService;
use crate::conversation::SessionStore;
use crate::mistakes::domain::practice::InputKind;
use crate::mistakes::domain::rules::RuleKey;
use crate::mistakes::infra::SessionMistakeStore;
use crate::mistakes::ports::{LessonOutcome, LessonStore};
use crate::mistakes::test_support::*;
use std::sync::Arc;

struct Fixture {
    sessions: SessionStore,
    notifier: Arc<CountingNotifier>,
    service: SelfFixService,
    seeded: Seeded,
    store: SessionMistakeStore,
}

fn fixture() -> Fixture {
    let sessions = SessionStore::default();
    let store = SessionMistakeStore::new(sessions.clone());
    let notifier = Arc::new(CountingNotifier::default());
    let service = SelfFixService::new(
        Arc::new(store.clone()),
        notifier.clone(),
        Arc::new(FixedClock::at(NOW + 10_000)),
    );
    let seeded = seed_session(&sessions, "Where were you?");
    Fixture {
        sessions,
        notifier,
        service,
        seeded,
        store,
    }
}

impl Fixture {
    fn session(&self) -> u64 {
        u64::try_from(self.seeded.session_id).unwrap()
    }

    fn mistake(&mut self, said: &str, corrected: &str) -> (u64, i64) {
        let sequence = self.seeded.next_sequence;
        let id = add_mistake(
            &self.sessions,
            &mut self.seeded,
            said,
            corrected,
            "Where were you?",
        );
        let outcome = LessonOutcome {
            lessons: vec![(id, ready_lesson(RuleKey::PastSimpleVsPresentPerfect))],
            ..LessonOutcome::default()
        };
        self.store.save(&outcome, NOW).unwrap();
        (id, sequence)
    }

    fn ladder(&self, id: u64) -> i64 {
        single(
            &self.sessions,
            "SELECT ladder_step FROM mistakes WHERE id = ?1",
            id,
        )
    }

    fn set(&self, id: u64, sql: &str) {
        self.sessions
            .with_connection(|connection| {
                connection.execute(
                    &format!("UPDATE mistakes SET {sql} WHERE id = ?1"),
                    [i64::try_from(id).unwrap()],
                )
            })
            .unwrap();
    }
}

#[test]
fn a_turn_with_a_mistake_offers_its_own_sentence_to_fix() {
    let mut f = fixture();
    let (id, sequence) = f.mistake("I go there", "I went there");

    let view = f.service.get(f.session(), sequence).unwrap().unwrap();

    assert_eq!(view.prompt.mistake_id, id);
    assert_eq!(view.prompt.prefill, "I go there");
    assert!(view.result.is_none());
}

#[test]
fn a_turn_without_a_open_mistake_offers_nothing() {
    let mut f = fixture();
    let (fixed, fixed_sequence) = f.mistake("I go there", "I went there");
    f.set(fixed, "fixed_at = 5");
    let (archived, archived_sequence) = f.mistake("she go", "she went");
    f.set(archived, "status = 'archived'");
    let clean = add_turn(&f.sessions, &mut f.seeded, "All good.", "Why?");
    for sequence in [fixed_sequence, archived_sequence, clean, 99] {
        assert_eq!(f.service.get(f.session(), sequence).unwrap(), None);
        assert_eq!(
            f.service
                .answer(f.session(), sequence, Some("x"), InputKind::Typed)
                .unwrap(),
            None
        );
    }
}

#[test]
fn a_correct_first_fix_moves_the_ladder_once_and_the_first_answer_is_final() {
    let mut f = fixture();
    let (id, sequence) = f.mistake("I go there", "I went there");

    let hit = f
        .service
        .answer(
            f.session(),
            sequence,
            Some("I went there."),
            InputKind::Typed,
        )
        .unwrap()
        .unwrap();

    let result = hit.result.unwrap();
    assert!(result.passed && result.note == "You fixed it yourself.");
    assert_eq!(result.new_step, Some(2));
    assert_eq!(f.ladder(id), 2);
    assert_eq!(f.notifier.0.lock().unwrap().len(), 1);

    let again = f
        .service
        .answer(f.session(), sequence, Some("nonsense"), InputKind::Typed)
        .unwrap()
        .unwrap();
    assert_eq!(again.result.unwrap(), result);
    let shown = f
        .service
        .answer(f.session(), sequence, None, InputKind::Typed);
    assert_eq!(shown.unwrap().unwrap().result.unwrap(), result);
    assert_eq!(f.ladder(id), 2);
    assert_eq!(
        f.service
            .get(f.session(), sequence)
            .unwrap()
            .unwrap()
            .result,
        Some(result)
    );
}

#[test]
fn a_miss_shows_the_typed_diff_and_a_shown_answer_moves_nothing() {
    let mut f = fixture();
    let (missed, missed_sequence) = f.mistake("I go there", "I went there");
    let (shown, shown_sequence) = f.mistake("she go home", "she went home");

    let miss = f
        .service
        .answer(
            f.session(),
            missed_sequence,
            Some("I goes there"),
            InputKind::Typed,
        )
        .unwrap()
        .unwrap()
        .result
        .unwrap();
    assert!(!miss.passed && miss.typed.is_some());
    assert_eq!(miss.keep, "I went there");

    let show = f
        .service
        .answer(f.session(), shown_sequence, None, InputKind::Typed)
        .unwrap()
        .unwrap()
        .result
        .unwrap();
    assert!(show.shown && !show.passed && show.typed.is_none());
    assert_eq!(show.note, "Here is the version to keep.");

    assert_eq!((f.ladder(missed), f.ladder(shown)), (1, 1));
    assert!(f.notifier.0.lock().unwrap().is_empty());
}

#[test]
fn a_spoken_fix_may_carry_extra_words() {
    let mut f = fixture();
    let (_, sequence) = f.mistake("I go there", "I went there");
    let result = f
        .service
        .answer(
            f.session(),
            sequence,
            Some("well I went there yesterday"),
            InputKind::Spoken,
        )
        .unwrap()
        .unwrap()
        .result
        .unwrap();
    assert!(result.passed);
}

#[test]
fn an_empty_answer_is_rejected() {
    let mut f = fixture();
    let (_, sequence) = f.mistake("I go there", "I went there");
    assert!(f
        .service
        .answer(f.session(), sequence, Some("  "), InputKind::Typed)
        .is_err());
}
