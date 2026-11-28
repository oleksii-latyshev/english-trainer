use crate::say_better::error::SayBetterError;
use crate::say_better::test_support::harness;

const BETTER: &str = "Well, I get by on this";
const WORSE: &str = "I do it somehow";

#[test]
fn only_answers_from_earlier_days_with_a_better_version_are_offered() {
    let h = harness();
    h.add_answer(0, "Today?", "I did it", "get by");
    h.add_answer(2, "Earlier?", "I did it", "get by");
    assert_eq!(h.service.overview().unwrap().due_count, 1);
    let run = h.service.start().unwrap();
    assert_eq!(run.cards.len(), 1);
    assert_eq!(run.cards[0].question, "Earlier?");
    assert_eq!(run.cards[0].said, "I did it");
}

#[test]
fn a_run_holds_at_most_five_cards_but_the_count_has_them_all() {
    let h = harness();
    for index in 0..7 {
        h.add_answer(2, "Q?", "I did it", &format!("phrase {index}"));
    }
    assert_eq!(h.service.overview().unwrap().due_count, 7);
    assert_eq!(h.service.start().unwrap().cards.len(), 5);
}

#[test]
fn nothing_due_is_an_error_to_start() {
    let h = harness();
    assert!(matches!(
        h.service.start(),
        Err(SayBetterError::NothingToPractice)
    ));
}

#[test]
fn a_pass_comes_back_in_three_days_and_a_second_pass_leaves() {
    let h = harness();
    let id = h.add_answer(2, "Q?", "I did it", "get by");
    let first = h.service.answer(id, 1, BETTER).unwrap();
    assert!(first.passed);
    assert!(!first.left_queue);
    assert_eq!(first.comes_back_in_days, Some(3));
    assert_eq!(h.service.overview().unwrap().due_count, 0);
    h.move_days(2);
    assert_eq!(h.service.overview().unwrap().due_count, 0);
    h.move_days(1);
    assert_eq!(h.service.overview().unwrap().due_count, 1);
    let second = h.service.answer(id, 1, BETTER).unwrap();
    assert!(second.passed && second.left_queue);
    assert_eq!(second.comes_back_in_days, None);
    h.move_days(30);
    assert_eq!(h.service.overview().unwrap().due_count, 0);
}

#[test]
fn a_miss_returns_tomorrow_and_does_not_count_as_a_pass() {
    let h = harness();
    let id = h.add_answer(2, "Q?", "I did it", "get by");
    let missed = h.service.answer(id, 1, WORSE).unwrap();
    assert!(!missed.passed);
    assert_eq!(missed.comes_back_in_days, Some(1));
    assert!(!missed.comparison.words_to_take[0].said);
    assert_eq!(h.service.overview().unwrap().due_count, 0);
    h.move_days(1);
    assert_eq!(h.service.overview().unwrap().due_count, 1);
    let passed = h.service.answer(id, 1, BETTER).unwrap();
    assert!(passed.passed);
    assert!(!passed.left_queue);
}

#[test]
fn an_answer_cannot_be_scored_twice_on_the_same_day() {
    let h = harness();
    let id = h.add_answer(2, "Q?", "I did it", "get by");
    h.service.answer(id, 1, WORSE).unwrap();
    assert!(matches!(
        h.service.answer(id, 1, BETTER),
        Err(SayBetterError::NotDue)
    ));
}

#[test]
fn an_empty_answer_and_a_foreign_answer_are_rejected() {
    let h = harness();
    let id = h.add_answer(2, "Q?", "I did it", "get by");
    assert!(matches!(
        h.service.answer(id, 1, "   "),
        Err(SayBetterError::InvalidAnswer)
    ));
    assert!(matches!(
        h.service.answer(id + 99, 1, BETTER),
        Err(SayBetterError::NotDue)
    ));
}

#[test]
fn answers_with_a_usage_win_come_first() {
    let h = harness();
    let plain = h.add_answer(2, "Plain?", "I did it", "get by");
    let won = h.add_answer(5, "Won?", "I did it", "carry on");
    h.add_win(won);
    let run = h.service.start().unwrap();
    assert_eq!(
        run.cards
            .iter()
            .map(|card| card.session_id)
            .collect::<Vec<_>>(),
        [won, plain]
    );
}
