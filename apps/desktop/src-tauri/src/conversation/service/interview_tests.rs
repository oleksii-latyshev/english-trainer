use super::*;
use crate::conversation::domain::topics::TOPIC_JOB_INTERVIEW_BEHAVIOURAL;
use crate::conversation::domain::{PracticeSession, StartPracticeOptions};
use crate::providers::{ConversationTurn, InterviewMove};

const FULL_ANSWER: &str = "Last year I led the move of our billing service to smaller services, \
    we planned it in phases, measured every step, and finished two weeks early without downtime.";

fn reply() -> ConversationTurn {
    ConversationTurn {
        interview: None,
        spoken_reply: "Thank you.".into(),
        question: Some("Next?".into()),
        session_phase: "conversation".into(),
        is_complete: false,
        provider_latency_ms: None,
        first_token_ms: None,
        answered_by: None,
        phrase_hint: None,
        phrases: None,
        corrected_words: None,
    }
}

fn interview_options() -> StartPracticeOptions {
    StartPracticeOptions {
        topic_id: Some(TOPIC_JOB_INTERVIEW_BEHAVIOURAL.into()),
        mock_interview: true,
        steer_to_rule: false,
        ..Default::default()
    }
}

fn start(store: &SessionStore) -> PracticeSession {
    store
        .start_practice_session(Some(interview_options()))
        .unwrap()
}

#[test]
fn a_mock_interview_opens_with_the_first_planned_question_at_question_one_of_six() {
    let store = SessionStore::default();
    let session = start(&store);
    let progress = session.interview.unwrap();
    assert_eq!((progress.question_number, progress.question_total), (1, 6));
    assert!(!progress.is_finished);
    assert_eq!(session.target_turns, 6);
    assert_eq!(session.topic_id, TOPIC_JOB_INTERVIEW_BEHAVIOURAL);
    assert!(session.opening_question.contains("technical disagreement"));
}

#[test]
fn an_ordinary_session_has_no_interview() {
    let store = SessionStore::default();
    let session = store.start().unwrap();
    assert!(session.interview.is_none());
    let mut seen = None;
    store
        .send_turn(session.session_id, "Hello there.".into(), |context| {
            seen = Some(context.interview.clone());
            Ok(reply())
        })
        .unwrap();
    assert_eq!(seen, Some(None));
}

#[test]
fn a_thin_answer_gets_one_follow_up_and_then_the_second_question() {
    let store = SessionStore::default();
    let id = start(&store).session_id;
    let mut directives = Vec::new();
    for answer in ["It was fine.", "We just talked."] {
        store
            .send_turn(id, answer.into(), |context| {
                directives.push(context.interview.clone().unwrap());
                Ok(reply())
            })
            .unwrap();
    }
    assert_eq!(directives[0].step, InterviewMove::FollowUp);
    assert_eq!(directives[0].question_number, 1);
    assert_eq!(directives[1].step, InterviewMove::NextQuestion);
    assert_eq!(directives[1].question_number, 2);
    let progress = store.get_active().unwrap().unwrap().interview.unwrap();
    assert_eq!(progress.question_number, 2);
}

#[test]
fn a_full_answer_skips_the_follow_up() {
    let store = SessionStore::default();
    let id = start(&store).session_id;
    let mut step = None;
    store
        .send_turn(id, FULL_ANSWER.into(), |context| {
            step = context.interview.as_ref().map(|d| d.step);
            Ok(reply())
        })
        .unwrap();
    assert_eq!(step, Some(InterviewMove::NextQuestion));
}

#[test]
fn the_last_answer_gets_a_scripted_closing_without_a_provider_call_and_ends_the_interview() {
    let store = SessionStore::default();
    let id = start(&store).session_id;
    for _ in 0..5 {
        store
            .send_turn(id, FULL_ANSWER.into(), |_| Ok(reply()))
            .unwrap();
    }
    let mut called = false;
    let closing = store
        .send_turn(id, FULL_ANSWER.into(), |_| {
            called = true;
            Ok(reply())
        })
        .unwrap();
    assert!(!called);
    assert!(closing.is_complete);
    assert!(closing.question.is_none());
    assert!(closing.spoken_reply.contains("last question"));
    let progress = store.get_active().unwrap().unwrap().interview.unwrap();
    assert!(progress.is_finished);
    assert_eq!(progress.question_number, 6);
    assert!(store
        .send_turn(id, FULL_ANSWER.into(), |_| Ok(reply()))
        .is_err());
    let finished = store.finish(id).unwrap();
    assert_eq!(finished.turn_count, 6);
}

#[test]
fn a_restart_resumes_the_same_plan_and_position() {
    let path = std::env::temp_dir().join(format!(
        "english-trainer-interview-{}.sqlite3",
        std::process::id()
    ));
    drop(std::fs::remove_file(&path));
    let (id, opening) = {
        let store = SessionStore::open(&path).unwrap();
        let session = start(&store);
        store
            .send_turn(session.session_id, "Short.".into(), |_| Ok(reply()))
            .unwrap();
        store
            .send_turn(session.session_id, FULL_ANSWER.into(), |_| Ok(reply()))
            .unwrap();
        (session.session_id, session.opening_question)
    };
    let reopened = SessionStore::open(&path).unwrap();
    let active = reopened.get_active().unwrap().unwrap();
    assert_eq!(active.session_id, id);
    let progress = active.interview.unwrap();
    assert_eq!((progress.question_number, progress.question_total), (2, 6));
    let mut question = String::new();
    reopened
        .send_turn(id, FULL_ANSWER.into(), |context| {
            question = context.interview.clone().unwrap().question;
            Ok(reply())
        })
        .unwrap();
    assert_ne!(question, opening);
    let progress = reopened.get_active().unwrap().unwrap().interview.unwrap();
    assert_eq!(progress.question_number, 3);
    drop(std::fs::remove_file(&path));
}

fn role_play_options() -> StartPracticeOptions {
    StartPracticeOptions {
        topic_id: Some(crate::conversation::domain::topics::TOPIC_ROLE_PLAY_ESTIMATE.into()),
        mock_interview: true,
        ..Default::default()
    }
}

#[test]
fn a_role_play_opens_with_the_other_person_and_carries_its_brief_and_scene() {
    let store = SessionStore::default();
    let session = store
        .start_practice_session(Some(role_play_options()))
        .unwrap();
    let progress = session.interview.unwrap();
    assert_eq!((progress.question_number, progress.question_total), (1, 4));
    assert_eq!(session.target_turns, 4);
    assert!(session.opening_question.contains("by Friday"));
    let brief = session.role_play.unwrap();
    assert_eq!(brief.title, "Push back on an estimate");
    assert_eq!(brief.points.len(), 3);
    assert!(brief.situation.contains("API"));
    let mut directive = None;
    store
        .send_turn(session.session_id, FULL_ANSWER.into(), |context| {
            directive = context.interview.clone();
            Ok(reply())
        })
        .unwrap();
    let directive = directive.unwrap();
    assert_eq!(directive.step, InterviewMove::NextQuestion);
    assert!(directive.scene.unwrap().role.contains("product manager"));
}

#[test]
fn an_interview_has_no_role_play_brief_or_scene() {
    let store = SessionStore::default();
    let session = start(&store);
    assert!(session.role_play.is_none());
    let mut scene = Some(None);
    store
        .send_turn(session.session_id, FULL_ANSWER.into(), |context| {
            scene = context.interview.as_ref().map(|d| d.scene.clone());
            Ok(reply())
        })
        .unwrap();
    assert_eq!(scene, Some(None));
}

#[test]
fn a_role_play_closes_with_its_own_line_and_the_debrief_checks_the_goal() {
    let store = SessionStore::default();
    let id = store
        .start_practice_session(Some(role_play_options()))
        .unwrap()
        .session_id;
    for _ in 0..3 {
        store
            .send_turn(id, FULL_ANSWER.into(), |_| Ok(reply()))
            .unwrap();
    }
    let closing = store
        .send_turn(id, FULL_ANSWER.into(), |_| Ok(reply()))
        .unwrap();
    assert!(closing.is_complete);
    assert!(closing.spoken_reply.contains("back to the client"));
    for (sequence, met) in [
        (1, vec!["concern"]),
        (2, vec!["reason"]),
        (3, vec![]),
        (4, vec![]),
    ] {
        let feedback = crate::providers::TurnFeedback {
            b2_rewrite: FULL_ANSWER.into(),
            goal: Some(crate::providers::GoalCoverage {
                met: met.into_iter().map(String::from).collect(),
            }),
            ..Default::default()
        };
        store
            .save_feedback(id, sequence, FULL_ANSWER, &feedback)
            .unwrap();
    }
    let goal = store.dialogue(id).unwrap().role_play.unwrap();
    assert_eq!(
        goal.status,
        crate::conversation::domain::role_play::GoalStatus::NotReached
    );
    let missed: Vec<_> = goal.points.iter().filter(|point| !point.is_met).collect();
    assert_eq!(missed.len(), 1);
    assert!(!missed[0].phrases.is_empty());
    store.finish(id).unwrap();
    assert!(store.dialogue(id).unwrap().role_play.is_some());
}
