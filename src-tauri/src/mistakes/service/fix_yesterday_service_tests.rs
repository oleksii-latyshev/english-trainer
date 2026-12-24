use super::FixYesterdayService;
use crate::conversation::SessionStore;
use crate::mistakes::domain::fix_yesterday::CHECKING_NOTE;
use crate::mistakes::domain::ladder::DAY_MS;
use crate::mistakes::domain::practice::{InputKind, MISS_NOTE};
use crate::mistakes::domain::rules::RuleKey;
use crate::mistakes::domain::self_fix::{SelfFixResult, SLIP_NOTE};
use crate::mistakes::domain::typed_diff::DiffMark;
use crate::mistakes::error::CheckError;
use crate::mistakes::infra::SessionMistakeStore;
use crate::mistakes::ports::{LessonOutcome, LessonStore};
use crate::mistakes::test_support::*;
use std::sync::Arc;

const LATER: i64 = NOW + 10_000;

struct Fixture {
    sessions: SessionStore,
    notifier: Arc<CountingNotifier>,
    checker: Arc<FakeChecker>,
    service: FixYesterdayService,
    seeded: Seeded,
    store: SessionMistakeStore,
}

fn fixture() -> Fixture {
    fixture_with(FakeChecker::default())
}

fn fixture_with(checker: FakeChecker) -> Fixture {
    let checker = Arc::new(checker);
    let sessions = SessionStore::default();
    let store = SessionMistakeStore::new(sessions.clone());
    let notifier = Arc::new(CountingNotifier::default());
    let service = FixYesterdayService::new(
        Arc::new(store.clone()),
        checker.clone(),
        notifier.clone(),
        Arc::new(FixedClock::at(LATER)),
    );
    let seeded = seed_session(&sessions, "Where were you?");
    Fixture {
        sessions,
        notifier,
        checker,
        service,
        seeded,
        store,
    }
}

impl Fixture {
    fn mistake(&mut self, said: &str, corrected: &str) -> u64 {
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

    fn type_fix(&self, answer: &str) -> SelfFixResult {
        self.service
            .answer(0, Some(answer), InputKind::Typed)
            .unwrap();
        self.result()
    }

    fn result(&self) -> SelfFixResult {
        self.service.start().unwrap().cards[0]
            .result
            .clone()
            .unwrap()
    }

    fn step(&self, id: u64) -> i64 {
        self.number("SELECT ladder_step FROM mistakes WHERE id = ?1", id)
    }

    fn next_review(&self, id: u64) -> i64 {
        self.number("SELECT next_review_at FROM mistakes WHERE id = ?1", id)
    }

    fn number(&self, sql: &str, id: u64) -> i64 {
        single(&self.sessions, sql, id)
    }
}

#[test]
fn due_mistakes_open_as_cards_with_the_own_sentence_marked_and_a_hint() {
    let mut fixture = fixture();
    fixture.mistake("I have went home yesterday.", "I went home yesterday.");
    let view = fixture.service.start().unwrap();
    assert_eq!(view.cards.len(), 1);
    let card = &view.cards[0];
    assert_eq!(card.position, 0);
    assert_eq!(card.prompt.question, "Where were you?");
    assert_eq!(card.prompt.prefill, "I have went home yesterday.");
    assert!(card.prompt.said_words.iter().any(|word| word.flagged));
    assert!(!card.prompt.hint_line.is_empty());
    assert_eq!(card.result, None);
}

#[test]
fn nothing_due_gives_no_cards() {
    let mut fixture = fixture();
    let id = fixture.mistake("I have went home.", "I went home.");
    fixture.set(id, &format!("next_review_at = {}", LATER + 1));
    assert!(fixture.service.start().unwrap().cards.is_empty());
}

#[test]
fn the_set_is_chosen_once_a_day() {
    let mut fixture = fixture();
    fixture.mistake("I have went home.", "I went home.");
    assert_eq!(fixture.service.start().unwrap().cards.len(), 1);
    fixture.mistake("She don't know.", "She doesn't know.");
    assert_eq!(fixture.service.start().unwrap().cards.len(), 1);
}

#[test]
fn fixing_it_yourself_moves_the_mistake_up_the_ladder_once() {
    let mut fixture = fixture();
    let id = fixture.mistake("I have went home.", "I went home.");
    let view = fixture
        .service
        .answer(0, Some("I went home."), InputKind::Typed)
        .unwrap();
    let result = view.cards[0].result.clone().unwrap();
    assert!(result.passed);
    assert_eq!(result.keep, "I went home.");
    assert_eq!(result.new_step, Some(2));
    assert_eq!(
        fixture.number("SELECT ladder_step FROM mistakes WHERE id = ?1", id),
        2
    );
    let again = fixture
        .service
        .answer(0, Some("I have went home."), InputKind::Typed)
        .unwrap();
    assert!(again.cards[0].result.as_ref().unwrap().passed);
    assert_eq!(fixture.notifier.0.lock().unwrap().len(), 1);
}

#[test]
fn show_me_keeps_the_step_and_brings_the_mistake_back_tomorrow() {
    let mut fixture = fixture();
    let id = fixture.mistake("I have went home.", "I went home.");
    let view = fixture.service.answer(0, None, InputKind::Typed).unwrap();
    let result = view.cards[0].result.clone().unwrap();
    assert!(!result.passed);
    assert!(result.shown);
    assert_eq!(result.new_step, None);
    assert_eq!(
        fixture.number("SELECT ladder_step FROM mistakes WHERE id = ?1", id),
        1
    );
    assert!(fixture.number("SELECT next_review_at FROM mistakes WHERE id = ?1", id) > LATER);
}

#[test]
fn saying_it_aloud_comes_after_the_fix_and_is_saved_once() {
    let mut fixture = fixture();
    fixture.mistake("I have went home.", "I went home.");
    fixture.service.start().unwrap();
    let early = fixture.service.say(0, Some("I went home")).unwrap();
    assert_eq!(early.cards[0].said, None);
    fixture
        .service
        .answer(0, Some("I went home."), InputKind::Typed)
        .unwrap();
    let said = fixture.service.say(0, Some("I went home")).unwrap();
    let aloud = said.cards[0].said.clone().unwrap();
    assert!(aloud.passed);
    assert_eq!(aloud.heard.as_deref(), Some("I went home"));
    let later = fixture.service.say(0, None).unwrap();
    assert_eq!(later.cards[0].said, Some(aloud));
}

#[test]
fn moving_on_without_saying_it_is_kept_as_not_said() {
    let mut fixture = fixture();
    fixture.mistake("I have went home.", "I went home.");
    fixture.service.answer(0, None, InputKind::Typed).unwrap();
    let view = fixture.service.say(0, None).unwrap();
    let said = view.cards[0].said.clone().unwrap();
    assert_eq!(said.heard, None);
    assert!(!said.passed);
}

#[test]
fn an_unknown_card_or_an_empty_answer_is_refused() {
    let mut fixture = fixture();
    fixture.mistake("I have went home.", "I went home.");
    fixture.service.start().unwrap();
    assert!(fixture
        .service
        .answer(4, Some("I went home."), InputKind::Typed)
        .is_err());
    assert!(fixture
        .service
        .answer(0, Some("  "), InputKind::Typed)
        .is_err());
}

#[test]
fn the_last_lesson_conversation_brings_its_mistakes_even_when_not_due() {
    let mut fixture = fixture();
    let id = fixture.mistake("I have went home.", "I went home.");
    fixture.set(id, &format!("next_review_at = {}", LATER + 1));
    let session_id = fixture.seeded.session_id;
    fixture
        .sessions
        .with_connection(|connection| {
            connection.execute(
                "INSERT INTO lessons (day, fix_yesterday, talk, debrief, lock_in, retell,
                                      session_id, started_at, updated_at)
                 VALUES ('2000-01-01', 'done', 'done', 'done', 'done', 'done', ?1, 0, 0)",
                [session_id],
            )
        })
        .unwrap();
    assert_eq!(fixture.service.start().unwrap().cards.len(), 1);
}

#[test]
fn tomorrow_previews_the_set_without_creating_entries() {
    let mut fixture = fixture();
    let id = fixture.mistake("I have went home.", "I went home.");
    fixture.set(id, &format!("next_review_at = {}", LATER + 60_000));
    let items = fixture.service.tomorrow().unwrap();
    assert_eq!(
        items.iter().map(|item| item.mistake_id).collect::<Vec<_>>(),
        [id]
    );
    let stored: i64 = fixture
        .sessions
        .with_connection(|connection| {
            connection.query_row("SELECT COUNT(*) FROM fix_yesterday_items", [], |row| {
                row.get(0)
            })
        })
        .unwrap();
    assert_eq!(stored, 0);
}

#[test]
fn a_mistake_that_came_back_misses_a_step_and_is_due_tomorrow() {
    let mut fixture = fixture();
    let id = fixture.mistake("I have went home.", "I went home.");
    fixture.set(id, "ladder_step = 3");
    fixture.service.came_back(&[id]).unwrap();
    assert_eq!(
        fixture.number("SELECT ladder_step FROM mistakes WHERE id = ?1", id),
        3
    );
    assert!(fixture.number("SELECT next_review_at FROM mistakes WHERE id = ?1", id) > LATER);
    assert_eq!(fixture.notifier.0.lock().unwrap().len(), 1);
}

#[test]
fn a_fixed_mistake_is_left_alone_when_it_comes_back() {
    let mut fixture = fixture();
    let id = fixture.mistake("I have went home.", "I went home.");
    fixture.set(id, "fixed_at = 5");
    fixture.service.came_back(&[id]).unwrap();
    assert!(fixture.notifier.0.lock().unwrap().is_empty());
}

const SAID: &str = "I work with them since May.";
const KEEP: &str = "I have worked with them since May.";

#[test]
fn a_fixed_mistake_with_another_slip_moves_up_and_shows_the_slip() {
    let mut fixture = fixture();
    let id = fixture.mistake(SAID, KEEP);
    let result = fixture.type_fix("I have worked for them since May.");
    assert!(result.passed);
    assert_eq!(result.note, SLIP_NOTE);
    assert_eq!(result.keep, KEEP);
    assert_eq!(result.new_step, Some(2));
    assert!(result
        .typed
        .unwrap()
        .iter()
        .any(|word| word.mark == DiffMark::Wrong && word.text == "for"));
    assert_eq!(fixture.step(id), 2);
    fixture.service.settle_checks().unwrap();
    assert_eq!(fixture.checker.calls(), 0);
}

#[test]
fn an_answer_that_leaves_the_mistake_is_missed_at_once() {
    let mut fixture = fixture();
    let id = fixture.mistake(SAID, KEEP);
    let result = fixture.type_fix("I work with them since June.");
    assert!(!result.passed);
    assert_eq!(result.note, MISS_NOTE);
    fixture.service.settle_checks().unwrap();
    assert_eq!(fixture.checker.calls(), 0);
    assert_eq!(fixture.step(id), 1);
}

#[test]
fn a_different_answer_is_not_called_wrong_and_a_later_pass_moves_the_mistake_up() {
    let mut fixture = fixture_with(FakeChecker::replying(vec![verdict(
        true,
        "That works too.",
    )]));
    let id = fixture.mistake(SAID, KEEP);
    let result = fixture.type_fix("I have been working with them since May.");
    assert!(!result.passed);
    assert_eq!(result.note, CHECKING_NOTE);
    assert!(result
        .typed
        .unwrap()
        .iter()
        .all(|word| word.mark == DiffMark::Kept));
    assert_eq!(fixture.step(id), 1);
    assert!(fixture.next_review(id) <= LATER + DAY_MS);
    assert_eq!(fixture.checker.calls(), 0);

    fixture.service.settle_checks().unwrap();

    let settled = fixture.result();
    assert!(settled.passed);
    assert_eq!(settled.note, "That works too.");
    assert_eq!(settled.new_step, Some(2));
    assert_eq!(fixture.step(id), 2);
    assert_eq!(fixture.next_review(id), LATER + DAY_MS);
    assert_eq!(fixture.notifier.0.lock().unwrap().len(), 2);
    let request = fixture.checker.requests.lock().unwrap()[0].clone();
    assert_eq!(request.said, SAID);
    assert_eq!(request.answer, "I have been working with them since May.");
    fixture.service.settle_checks().unwrap();
    assert_eq!(fixture.checker.calls(), 1);
}

#[test]
fn a_wrong_answer_that_differs_settles_as_a_miss_and_keeps_the_step() {
    let mut fixture = fixture_with(FakeChecker::replying(vec![verdict(
        false,
        "It still needs the present perfect.",
    )]));
    let id = fixture.mistake(SAID, KEEP);
    fixture.type_fix("I am work with them since May.");
    fixture.service.settle_checks().unwrap();
    let settled = fixture.result();
    assert!(!settled.passed);
    assert_eq!(settled.note, "It still needs the present perfect.");
    assert!(settled
        .typed
        .unwrap()
        .iter()
        .any(|word| word.mark == DiffMark::Missing));
    assert_eq!(settled.new_step, None);
    assert_eq!(fixture.step(id), 1);
}

#[test]
fn a_check_that_fails_stays_open_and_the_next_one_settles_it() {
    let mut fixture = fixture_with(FakeChecker::replying(vec![
        Err(CheckError::Failed),
        verdict(true, "That works too."),
    ]));
    fixture.mistake(SAID, KEEP);
    fixture.type_fix("I have been working with them since May.");
    assert!(fixture.service.settle_checks().is_err());
    assert_eq!(fixture.result().note, CHECKING_NOTE);
    fixture.service.settle_checks().unwrap();
    assert!(fixture.result().passed);
}
