use super::LockInService;
use crate::conversation::SessionStore;
use crate::mistakes::domain::ladder::next_local_day_start;
use crate::mistakes::domain::lock_in_view::{LockInAnswered, LockInPhase, LockInView};
use crate::mistakes::domain::practice::InputKind;
use crate::mistakes::domain::rules::RuleKey;
use crate::mistakes::domain::say_again::FixHeard;
use crate::mistakes::error::MistakesError;
use crate::mistakes::infra::SessionMistakeStore;
use crate::mistakes::ports::{LessonOutcome, LessonStore, LockInStore};
use crate::mistakes::test_support::*;
use std::sync::Arc;

struct Fixture {
    sessions: SessionStore,
    store: SessionMistakeStore,
    notifier: Arc<CountingNotifier>,
    service: LockInService,
    seeded: Seeded,
}

fn fixture() -> Fixture {
    let sessions = SessionStore::default();
    let store = SessionMistakeStore::new(sessions.clone());
    let notifier = Arc::new(CountingNotifier::default());
    let service = LockInService::new(
        Arc::new(store.clone()),
        notifier.clone(),
        Arc::new(FixedClock::at(NOW + 10_000)),
    );
    let seeded = seed_session(&sessions, "Where were you?");
    Fixture {
        sessions,
        store,
        notifier,
        service,
        seeded,
    }
}

impl Fixture {
    fn session(&self) -> u64 {
        u64::try_from(self.seeded.session_id).unwrap()
    }

    fn mistake(&mut self, said: &str, corrected: &str, rule: Option<RuleKey>) -> u64 {
        let id = add_mistake(
            &self.sessions,
            &mut self.seeded,
            said,
            corrected,
            "Where were you?",
        );
        if let Some(rule) = rule {
            let outcome = LessonOutcome {
                lessons: vec![(id, ready_lesson(rule))],
                ..LessonOutcome::default()
            };
            self.store.save(&outcome, NOW).unwrap();
        }
        id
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

    fn ladder(&self, id: u64) -> i64 {
        single(
            &self.sessions,
            "SELECT ladder_step FROM mistakes WHERE id = ?1",
            id,
        )
    }

    fn next_review(&self, id: u64) -> i64 {
        single(
            &self.sessions,
            "SELECT next_review_at FROM mistakes WHERE id = ?1",
            id,
        )
    }

    fn past_fix(&self, mut view: LockInView) -> LockInView {
        while view.card.as_ref().is_some_and(|card| card.round == 0) {
            view = self.service.show(view.lock_in_id).unwrap().view;
        }
        view
    }

    fn answer(&self, view: &LockInView, text: &str) -> Result<LockInAnswered, MistakesError> {
        self.service.answer(view.lock_in_id, text, InputKind::Typed)
    }
}

const WRONG: &str = "completely different words";

fn card_of(view: &LockInView) -> (u8, u64, bool) {
    let card = view.card.as_ref().unwrap();
    (card.round, card.mistake_id, card.is_retry)
}

#[test]
fn the_offer_lists_the_open_mistakes_of_this_conversation_only() {
    let mut f = fixture();
    assert_eq!(f.service.offer(f.session()).unwrap(), None);
    let open = f.mistake(
        "I go there",
        "I went there",
        Some(RuleKey::PastSimpleVsPresentPerfect),
    );
    let fixed = f.mistake("a b", "a c", None);
    f.set(fixed, "fixed_at = 5");
    let archived = f.mistake("c d", "c e", None);
    f.set(archived, "status = 'archived'");
    let other = seed_session(&f.sessions, "Other?");
    let mut other_seed = Seeded {
        session_id: other.session_id,
        next_sequence: 1,
    };
    add_mistake(&f.sessions, &mut other_seed, "x y", "x z", "Other?");

    let offer = f.service.offer(f.session()).unwrap().unwrap();
    assert_eq!(offer.phase, LockInPhase::NotStarted);
    assert_eq!(offer.mistakes.len(), 1);
    assert_eq!(offer.mistakes[0].mistake_id, open);
    assert_eq!(offer.minutes, 1);
    assert_eq!(offer.sheets.len(), 1);
}

#[test]
fn starting_creates_one_lock_in_and_reopening_resumes_it() {
    let mut f = fixture();
    f.mistake("I go there", "I went there", None);
    let first = f.service.start(f.session()).unwrap();
    assert_eq!(
        card_of(&first),
        (0, first.card.as_ref().unwrap().mistake_id, false)
    );
    assert!(!first.finished);
    f.mistake("she go home", "she goes home", None);
    let again = f.service.start(f.session()).unwrap();
    assert_eq!(again.lock_in_id, first.lock_in_id);
    let record = f.store.lock_in(first.lock_in_id).unwrap().unwrap();
    assert_eq!(record.items.len(), 1);
    assert_eq!(f.notifier.0.lock().unwrap().len(), 1);
}

#[test]
fn starting_without_open_mistakes_is_refused() {
    let f = fixture();
    assert!(matches!(
        f.service.start(f.session()),
        Err(MistakesError::NothingToPractice)
    ));
}

#[test]
fn a_miss_comes_back_once_at_the_end_of_its_round_and_resuming_keeps_the_progress() {
    let mut f = fixture();
    let first = f.mistake("I go there", "I went there", None);
    let second = f.mistake("she go home", "she goes home", None);
    let view = f.past_fix(f.service.start(f.session()).unwrap());
    let a = f.answer(&view, "I went there").unwrap();
    assert!(a.result.passed && !a.result.retry_queued);
    assert_eq!(a.result.note, "Right.");
    assert_eq!(card_of(&a.view), (1, second, false));
    let b = f.answer(&a.view, WRONG).unwrap();
    assert!(!b.result.passed && b.result.retry_queued);
    assert_eq!(b.result.keep, "she goes home");
    assert_eq!(card_of(&b.view), (1, second, true));
    assert_eq!((b.view.position, b.view.round_total), (3, 3));

    let offer = f.service.offer(f.session()).unwrap().unwrap();
    assert_eq!(
        (offer.phase, offer.round),
        (LockInPhase::InProgress, Some(1))
    );
    let resumed = f.service.start(f.session()).unwrap();
    assert_eq!(card_of(&resumed), (1, second, true));

    let retry = f.answer(&resumed, "she goes home").unwrap();
    assert!(retry.result.passed && retry.result.is_retry);
    assert_eq!(retry.result.note, "That matches the version to keep.");
    assert_eq!(card_of(&retry.view), (2, first, false));
    assert_eq!(f.ladder(second), 1);
}

#[test]
fn an_answer_without_words_is_rejected_and_nothing_is_saved() {
    let mut f = fixture();
    f.mistake("I go there", "I went there", None);
    let view = f.service.start(f.session()).unwrap();
    for wordless in ["   ", "-", " \u{2013} ..."] {
        assert!(matches!(
            f.answer(&view, wordless),
            Err(MistakesError::Rejected(_))
        ));
    }
    assert!(f
        .store
        .lock_in(view.lock_in_id)
        .unwrap()
        .unwrap()
        .attempts
        .is_empty());
    assert_eq!(card_of(&f.service.start(f.session()).unwrap()).0, 0);
}

fn run_to_the_end(
    f: &Fixture,
    mut view: LockInView,
    right: impl Fn(u8, u64) -> bool,
) -> LockInView {
    let mut guard = 0;
    while let Some(card) = view.card.clone() {
        let record = f.store.lock_in(view.lock_in_id).unwrap().unwrap();
        let item = record
            .items
            .iter()
            .find(|item| item.mistake_id == card.mistake_id)
            .unwrap();
        if card.round == 0 {
            view = f.service.show(view.lock_in_id).unwrap().view;
            continue;
        }
        let text = if right(card.round, card.mistake_id) && !card.is_retry {
            item.corrected.clone()
        } else {
            WRONG.to_string()
        };
        view = f.answer(&view, &text).unwrap().view;
        guard += 1;
        assert!(guard < 60);
    }
    view
}

#[test]
fn finishing_moves_each_mistake_up_by_its_first_try_passes_and_makes_it_due_tomorrow() {
    let mut f = fixture();
    let perfect = f.mistake("I go there", "I went there", None);
    let early = f.mistake("she go home", "she goes home", None);
    let high = f.mistake("he do it", "he does it", None);
    let fixed = f.mistake("they is here", "they are here", None);
    f.set(high, "ladder_step = 3");
    f.set(fixed, "fixed_at = 7");
    f.set(fixed, "next_review_at = 99");
    let view = f.service.start(f.session()).unwrap();
    let summary = run_to_the_end(&f, view, |round, id| {
        id == perfect || (id == early && round <= 2)
    });
    assert!(summary.finished);
    assert!(summary.card.is_none());
    let items = summary.summary.unwrap();
    let step_of = |id: u64| items.iter().find(|item| item.mistake_id == id).unwrap();
    assert_eq!(step_of(perfect).first_try, [true; 4]);
    assert_eq!(step_of(early).first_try, [true, true, false, false]);
    assert_eq!(f.ladder(perfect), 4);
    assert_eq!(f.ladder(early), 2);
    assert_eq!(f.ladder(high), 3);
    assert_eq!(f.ladder(fixed), 1);
    let offset = f.store.local_offset_ms(NOW + 10_000).unwrap();
    let tomorrow = next_local_day_start(NOW + 10_000, offset);
    for id in [perfect, early, high] {
        assert_eq!(f.next_review(id), tomorrow);
    }
    assert_eq!(f.next_review(fixed), 99);
    assert_eq!(step_of(perfect).step, 4);
    assert!(f.notifier.0.lock().unwrap().len() >= 2);
}

#[test]
fn a_finished_lock_in_is_done_in_the_offer_and_takes_no_more_answers() {
    let mut f = fixture();
    f.mistake("I go there", "I went there", None);
    let view = f.service.start(f.session()).unwrap();
    let summary = run_to_the_end(&f, view, |_, _| true);
    let offer = f.service.offer(f.session()).unwrap().unwrap();
    assert_eq!(offer.phase, LockInPhase::Done);
    assert!(matches!(
        f.answer(&summary, "I went there"),
        Err(MistakesError::LockInFinished)
    ));
    let reopened = f.service.start(f.session()).unwrap();
    assert!(reopened.finished && reopened.summary.is_some());
}

#[test]
fn an_unknown_lock_in_is_not_found() {
    let f = fixture();
    assert!(matches!(
        f.service.answer(99, "x", InputKind::Typed),
        Err(MistakesError::LockInNotFound(99))
    ));
}

fn start_target(f: &Fixture, session: u64) -> u64 {
    f.sessions
        .with_connection(|connection| {
            connection.execute(
                "INSERT INTO crutch_verdicts (phrase, is_crutch, why, situation, replacements, judged_at)
                 VALUES ('when we speak about', 1, 'It sounds like a script.', 'when you introduce a topic',
                         '[\"talking about\", \"when it comes to\"]', 1)",
                [],
            )?;
            connection.execute(
                "INSERT INTO mistakes (normalized_key, category, original_example, corrected_example,
                                       explanation, last_seen_at, next_review_at, rule_key)
                 VALUES ('crutch:when we speak about', 'crutch', 'x', 'y', 'z', 1, 1, 'word_choice')",
                [],
            )?;
            let mistake = connection.last_insert_rowid();
            connection.execute(
                "INSERT INTO crutch_targets (phrase, mistake_id, from_session_id, started_at)
                 VALUES ('when we speak about', ?1, ?2, 1)",
                rusqlite::params![mistake, i64::try_from(session).unwrap()],
            )?;
            Ok::<i64, rusqlite::Error>(mistake)
        })
        .map(|id| u64::try_from(id).unwrap())
        .unwrap()
}

#[test]
fn a_conversation_that_used_the_target_phrase_offers_it_first_with_the_replacements() {
    let mut f = fixture();
    f.mistake("I go there", "I went there", Some(RuleKey::Articles));
    add_turn(
        &f.sessions,
        &mut f.seeded,
        "Well. I think when we speak about food, I get hungry.",
        "What do you eat?",
    );
    let target = start_target(&f, 1);

    let candidates = f.store.candidates(f.session()).unwrap().candidates;
    let found = candidates
        .iter()
        .find(|candidate| candidate.is_target_phrase)
        .unwrap();

    assert_eq!(found.mistake_id, target);
    assert_eq!(found.rule_key, Some(RuleKey::WordChoice));
    assert_eq!(found.question, "Where were you?");
    assert_eq!(found.said, "I think when we speak about food, I get hungry");
    assert_eq!(found.corrected, "I think talking about food, I get hungry");
    assert_eq!(found.review_explanation, "It sounds like a script.");
    let lesson = found.lesson.as_ref().unwrap();
    assert_eq!(
        lesson.accepted,
        ["I think when it comes to food, I get hungry"]
    );
    assert_eq!(candidates.iter().filter(|c| c.is_target_phrase).count(), 1);

    let view = f.service.start(f.session()).unwrap();
    assert_eq!(card_of(&view).1, target);
}

#[test]
fn the_gap_and_write_rounds_accept_any_replacement_of_the_target() {
    let mut f = fixture();
    let other = f.mistake("I go there", "I went there", None);
    add_turn(
        &f.sessions,
        &mut f.seeded,
        "I think when we speak about food, I get hungry.",
        "What do you eat?",
    );
    let target = start_target(&f, 1);
    let view = f.past_fix(f.service.start(f.session()).unwrap());
    let round_one = f
        .answer(&view, "I think talking about food, I get hungry")
        .unwrap();
    let round_one = f.answer(&round_one.view, "I went there").unwrap();
    assert_eq!(card_of(&round_one.view), (2, target, false));

    let gap = f.answer(&round_one.view, "it comes to").unwrap();

    assert!(gap.result.passed);
    assert_eq!(card_of(&gap.view), (2, other, false));
    let gap_other = f.answer(&gap.view, "went").unwrap();
    assert!(gap_other.result.passed);
    let write = f
        .answer(
            &gap_other.view,
            "I think when it comes to food, I get hungry",
        )
        .unwrap();
    assert!(write.result.passed);
}

#[test]
fn a_conversation_without_the_target_phrase_gets_no_target_item() {
    let mut f = fixture();
    f.mistake("I go there", "I went there", None);
    add_turn(&f.sessions, &mut f.seeded, "Nothing special.", "Why?");
    start_target(&f, 1);

    let candidates = f.store.candidates(f.session()).unwrap().candidates;

    assert!(candidates
        .iter()
        .all(|candidate| !candidate.is_target_phrase));
}

#[test]
fn a_first_try_fix_it_adds_one_step_and_show_me_or_a_miss_adds_nothing() {
    let mut f = fixture();
    let fixed = f.mistake("I go there", "I went there", None);
    let missed = f.mistake("she go home", "she goes home", None);
    let shown = f.mistake("he do it", "he does it", None);
    let view = f.service.start(f.session()).unwrap();
    assert!(view.has_fix_round);
    let first = f.answer(&view, "I went there").unwrap();
    assert!(first.result.passed && first.result.note == "You fixed it yourself.");
    assert_eq!(card_of(&first.view), (0, missed, false));
    let second = f.answer(&first.view, WRONG).unwrap();
    assert!(!second.result.passed && !second.result.retry_queued);
    assert!(second.result.typed.is_some());
    assert_eq!(card_of(&second.view), (0, shown, false));
    let third = f.service.show(second.view.lock_in_id).unwrap();
    assert!(third.result.shown && !third.result.passed);
    assert_eq!(card_of(&third.view), (1, fixed, false));

    let end = run_to_the_end(&f, third.view, |round, _| round > 0);
    assert_eq!(
        end.summary
            .unwrap()
            .iter()
            .map(|item| item.self_fixed)
            .collect::<Vec<_>>(),
        [Some(true), Some(false), Some(false)]
    );
    assert_eq!(f.ladder(fixed), 4);
    assert_eq!(f.ladder(missed), 4);
    assert_eq!(f.ladder(shown), 4);
}

#[test]
fn a_fix_it_alone_moves_the_ladder_one_step() {
    let mut f = fixture();
    let id = f.mistake("I go there", "I went there", None);
    let view = f.service.start(f.session()).unwrap();
    let view = f.answer(&view, "I went there").unwrap().view;
    let end = run_to_the_end(&f, view, |_, _| false);
    assert_eq!(end.summary.unwrap()[0].self_fixed, Some(true));
    assert_eq!(f.ladder(id), 2);
}

#[test]
fn show_me_is_only_for_the_fix_round_and_is_stored_as_shown() {
    let mut f = fixture();
    f.mistake("I go there", "I went there", None);
    let view = f.service.start(f.session()).unwrap();
    let view = f.past_fix(view);
    assert!(matches!(
        f.service.show(view.lock_in_id),
        Err(MistakesError::Rejected(_))
    ));
    let stored: String = single(
        &f.sessions,
        "SELECT input FROM lock_in_attempts WHERE lock_in_id = ?1 AND round = 0",
        view.lock_in_id,
    );
    assert_eq!(stored, "shown");
}

#[test]
fn a_lock_in_in_progress_from_before_the_fix_round_continues_without_it() {
    let mut f = fixture();
    f.mistake("I go there", "I went there", None);
    let view = f.service.start(f.session()).unwrap();
    f.sessions
        .with_connection(|connection| {
            connection.execute(
                "INSERT INTO lock_in_attempts (lock_in_id, round, mistake_id, try_number, input, answer, passed, created_at)
                 SELECT ?1, 1, mistake_id, 1, 'typed', 'I went there', 1, 5 FROM mistake_occurrences LIMIT 1",
                [i64::try_from(view.lock_in_id).unwrap()],
            )
        })
        .unwrap();
    let resumed = f.service.start(f.session()).unwrap();
    assert!(!resumed.has_fix_round);
    assert_eq!(resumed.card.unwrap().round, 2);
}

#[test]
fn the_second_telling_is_checked_against_the_items_of_the_lock_in() {
    let mut fixture = fixture();
    fixture.mistake(
        "I have went home.",
        "I went home.",
        Some(RuleKey::PastSimpleVsPresentPerfect),
    );
    let session = fixture.session();
    let kept = fixture
        .service
        .heard_again(session, "Then I went home late.")
        .unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].heard, FixHeard::Kept);
    let back = fixture
        .service
        .heard_again(session, "I have went home.")
        .unwrap();
    assert_eq!(back[0].heard, FixHeard::CameBack);
}
