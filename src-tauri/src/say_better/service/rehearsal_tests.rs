use crate::say_better::test_support::harness;

const BETTER: &str = "Well, I get by on this";
const WORSE: &str = "I do it somehow";

fn sessions_of(run: &crate::say_better::domain::view::RehearsalRun) -> Vec<u64> {
    run.cards.iter().map(|card| card.session_id).collect()
}

#[test]
fn a_session_gives_three_answers_with_the_most_findings_first() {
    let h = harness();
    let id = h.add_answer_with_findings(0, "Q?", "I did it", "get by", 1);
    h.add_turn(id, 2, "I did it", "carry on", 3);
    h.add_turn(id, 3, "I did it", "look up", 0);
    h.add_turn(id, 4, "I did it", "pick up", 2);
    let run = h.service.start_rehearsal(Some(id)).unwrap();
    let sequences: Vec<u32> = run.cards.iter().map(|card| card.sequence).collect();
    assert_eq!(sequences, [2, 4, 1]);
}

#[test]
fn only_checkable_answers_are_offered() {
    let h = harness();
    let id = h.add_answer(0, "Q?", "   ", "get by");
    assert!(h
        .service
        .start_rehearsal(Some(id))
        .unwrap()
        .cards
        .is_empty());
    let id = h.add_answer(0, "Q?", "I did it", "get by");
    let run = h.service.start_rehearsal(Some(id)).unwrap();
    assert_eq!(run.cards.len(), 1);
    assert_eq!(run.cards[0].better, "I get by on this.");
    assert_eq!(run.cards[0].phrases, ["get by"]);
}

#[test]
fn the_recent_window_puts_due_answers_first_then_most_findings_and_caps_at_three() {
    let h = harness();
    let waiting = h.add_answer_with_findings(2, "Waiting?", "I did it", "get by", 5);
    h.service.answer(waiting, 1, BETTER).unwrap();
    let plain = h.add_answer_with_findings(3, "Plain?", "I did it", "carry on", 1);
    let rich = h.add_answer_with_findings(4, "Rich?", "I did it", "look up", 4);
    let extra = h.add_answer_with_findings(1, "Extra?", "I did it", "pick up", 2);
    let old = h.add_answer_with_findings(15, "Old?", "I did it", "turn up", 9);
    let run = h.service.start_rehearsal(None).unwrap();
    assert_eq!(sessions_of(&run), [rich, extra, plain]);
    assert!(!sessions_of(&run).contains(&old));
    assert!(!sessions_of(&run).contains(&waiting));
}

#[test]
fn the_recent_window_keeps_a_conversation_from_today() {
    let h = harness();
    let today = h.add_answer(0, "Today?", "I did it", "get by");
    let run = h.service.start_rehearsal(None).unwrap();
    assert_eq!(sessions_of(&run), [today]);
}

#[test]
fn the_first_two_passes_never_touch_the_schedule() {
    let h = harness();
    let id = h.add_answer(2, "Q?", "I did it", "get by");
    for pass in [1, 2] {
        let result = h
            .service
            .answer_rehearsal(id, 1, pass, BETTER, false)
            .unwrap();
        assert!(result.passed);
        assert_eq!(result.comes_back_in_days, None);
    }
    assert_eq!(h.service.overview().unwrap().due_count, 1);
}

#[test]
fn a_third_pass_with_peek_or_a_miss_never_touches_the_schedule() {
    let h = harness();
    let id = h.add_answer(2, "Q?", "I did it", "get by");
    let peeked = h.service.answer_rehearsal(id, 1, 3, BETTER, true).unwrap();
    assert!(peeked.passed);
    assert_eq!(peeked.comes_back_in_days, None);
    let missed = h.service.answer_rehearsal(id, 1, 3, WORSE, false).unwrap();
    assert!(!missed.passed);
    assert_eq!(missed.comes_back_in_days, None);
    assert!(!missed.comparison.words_to_take[0].said);
    assert_eq!(h.service.overview().unwrap().due_count, 1);
}

#[test]
fn a_clean_third_pass_advances_the_review_once_per_day() {
    let h = harness();
    let id = h.add_answer(2, "Q?", "I did it", "get by");
    let first = h.service.answer_rehearsal(id, 1, 3, BETTER, false).unwrap();
    assert_eq!(first.comes_back_in_days, Some(3));
    assert_eq!(h.service.overview().unwrap().due_count, 0);
    let again = h.service.answer_rehearsal(id, 1, 3, BETTER, false).unwrap();
    assert_eq!(again.comes_back_in_days, Some(3));
    h.move_days(3);
    assert_eq!(h.service.overview().unwrap().due_count, 1);
    let second = h.service.answer_rehearsal(id, 1, 3, BETTER, false).unwrap();
    assert_eq!(second.comes_back_in_days, None);
    assert_eq!(h.service.overview().unwrap().due_count, 0);
}

#[test]
fn an_unknown_pass_an_empty_answer_and_a_foreign_answer_are_rejected() {
    use crate::say_better::error::SayBetterError;
    let h = harness();
    let id = h.add_answer(2, "Q?", "I did it", "get by");
    assert!(matches!(
        h.service.answer_rehearsal(id, 1, 4, BETTER, false),
        Err(SayBetterError::UnknownPass)
    ));
    assert!(matches!(
        h.service.answer_rehearsal(id, 1, 1, "  ", false),
        Err(SayBetterError::InvalidAnswer)
    ));
    assert!(matches!(
        h.service.answer_rehearsal(id + 99, 1, 1, BETTER, false),
        Err(SayBetterError::NotRehearsable)
    ));
}
