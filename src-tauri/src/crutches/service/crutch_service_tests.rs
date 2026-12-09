use super::CrutchService;
use crate::conversation::SessionStore;
use crate::crutches::domain::connectors::CONNECTORS;
use crate::crutches::error::CrutchError;
use crate::crutches::infra::SessionCrutchStore;
use crate::crutches::test_support::{
    crutch_json, filler, natural_json, seed_session, shape_json, talk, ScriptedJudge, NOW,
};
use std::sync::Arc;

const PHRASE: &str = "when we speak about";
const OTHER: &str = "something like this";

fn service(sessions: &SessionStore, judge: Arc<ScriptedJudge>) -> CrutchService {
    for connector in CONNECTORS {
        let _ = sessions.with_connection(|connection| {
            connection.execute(
                "INSERT INTO connector_targets (word, from_session_id, started_at, done_session_id, done_at)
                 VALUES (?1, 0, 1, 0, 1)",
                [connector.word],
            )
        });
    }
    connector_service(sessions, judge)
}

fn connector_service(sessions: &SessionStore, judge: Arc<ScriptedJudge>) -> CrutchService {
    CrutchService::new(
        Arc::new(SessionCrutchStore::new(sessions.clone())),
        judge,
        || NOW,
    )
}

fn crutch_replies() -> Vec<serde_json::Value> {
    vec![crutch_json(PHRASE, &["talking about", "when it comes to"])]
}

fn heavy_start(sessions: &SessionStore) -> u64 {
    let mut last = 0;
    for _ in 0..3 {
        last = talk(sessions, &[(PHRASE, 3)], 60);
    }
    last
}

fn targets(sessions: &SessionStore) -> Vec<(String, i64, Option<i64>)> {
    sessions
        .with_connection(|connection| {
            let mut statement = connection.prepare(
                "SELECT phrase, from_session_id, done_session_id FROM crutch_targets ORDER BY id",
            )?;
            let rows =
                statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .unwrap_or_default()
}

fn mistake(sessions: &SessionStore, phrase: &str) -> (String, String, String, String, Option<i64>) {
    sessions
        .with_connection(|connection| {
            connection.query_row(
                "SELECT category, rule_key, original_example, corrected_example, fixed_at
                 FROM mistakes WHERE normalized_key = ?1",
                [format!("crutch:{phrase}")],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )
        })
        .unwrap()
}

#[test]
fn the_first_refresh_judges_the_chunk_and_picks_it_as_the_target() {
    let sessions = SessionStore::default();
    let latest = heavy_start(&sessions);
    let judge = Arc::new(ScriptedJudge::answering(crutch_replies()));
    let service = service(&sessions, judge.clone());

    let changed = service.refresh().unwrap();

    assert_eq!(changed, Some(latest));
    assert_eq!(judge.calls(), 1);
    let asked = judge.asked.lock().unwrap();
    assert_eq!(asked[0].len(), 1);
    assert_eq!(asked[0][0].phrase, PHRASE);
    assert_eq!(asked[0][0].example, PHRASE);
    assert_eq!(
        targets(&sessions),
        [(PHRASE.to_string(), i64::try_from(latest).unwrap(), None)]
    );
}

#[test]
fn the_target_brings_a_mistake_back_through_the_ladder() {
    let sessions = SessionStore::default();
    heavy_start(&sessions);
    service(
        &sessions,
        Arc::new(ScriptedJudge::answering(crutch_replies())),
    )
    .refresh()
    .unwrap();

    let (category, rule, said, better, fixed_at) = mistake(&sessions, PHRASE);

    assert_eq!(category, "crutch");
    assert_eq!(rule, "word_choice");
    assert_eq!(said, PHRASE);
    assert_eq!(better, "talking about");
    assert_eq!(fixed_at, None);
}

#[test]
fn a_judged_chunk_is_never_asked_again_and_a_second_refresh_changes_nothing() {
    let sessions = SessionStore::default();
    heavy_start(&sessions);
    let judge = Arc::new(ScriptedJudge::answering(crutch_replies()));
    let service = service(&sessions, judge.clone());
    service.refresh().unwrap();

    let again = service.refresh().unwrap();

    assert_eq!(again, None);
    assert_eq!(judge.calls(), 1);
    assert_eq!(targets(&sessions).len(), 1);
}

#[test]
fn a_failing_judge_keeps_what_is_stored_and_the_next_refresh_asks_again() {
    let sessions = SessionStore::default();
    heavy_start(&sessions);
    let judge = Arc::new(ScriptedJudge::with(vec![
        Err(CrutchError::JudgeFailed),
        Ok(serde_json::json!({ "verdicts": crutch_replies() })),
    ]));
    let service = service(&sessions, judge.clone());

    assert_eq!(service.refresh().unwrap(), None);
    assert!(targets(&sessions).is_empty());
    assert!(service.refresh().unwrap().is_some());

    assert_eq!(judge.calls(), 2);
    assert_eq!(targets(&sessions).len(), 1);
}

#[test]
fn an_invalid_verdict_is_dropped_and_asked_again_next_time() {
    let sessions = SessionStore::default();
    heavy_start(&sessions);
    let invalid = crutch_json(PHRASE, &["only one"]);
    let judge = Arc::new(ScriptedJudge::with(vec![
        Ok(serde_json::json!({ "verdicts": [invalid] })),
        Ok(serde_json::json!({ "verdicts": crutch_replies() })),
    ]));
    let service = service(&sessions, judge.clone());

    assert_eq!(service.refresh().unwrap(), None);
    assert!(service.refresh().unwrap().is_some());
    assert_eq!(judge.calls(), 2);
}

#[test]
fn a_natural_chunk_is_judged_once_and_never_becomes_a_target() {
    let sessions = SessionStore::default();
    heavy_start(&sessions);
    let judge = Arc::new(ScriptedJudge::answering(vec![natural_json(PHRASE)]));
    let service = service(&sessions, judge.clone());

    assert_eq!(service.refresh().unwrap(), None);
    assert_eq!(service.refresh().unwrap(), None);

    assert_eq!(judge.calls(), 1);
    assert!(targets(&sessions).is_empty());
}

#[test]
fn no_conversations_do_nothing() {
    let sessions = SessionStore::default();
    let judge = Arc::new(ScriptedJudge::default());

    assert_eq!(service(&sessions, judge.clone()).refresh().unwrap(), None);
    assert_eq!(judge.calls(), 0);
}

#[test]
fn three_calm_conversations_finish_the_target_and_the_next_crutch_follows() {
    let sessions = SessionStore::default();
    for _ in 0..3 {
        talk(&sessions, &[(PHRASE, 3), (OTHER, 2)], 60);
    }
    let judge = Arc::new(ScriptedJudge::answering(vec![
        crutch_json(PHRASE, &["talking about", "when it comes to"]),
        crutch_json(OTHER, &["like that", "this kind of thing"]),
    ]));
    let service = service(&sessions, judge);
    service.refresh().unwrap();
    assert_eq!(targets(&sessions)[0].0, PHRASE);
    talk(&sessions, &[(PHRASE, 1)], 60);
    talk(&sessions, &[], 60);
    assert_eq!(service.refresh().unwrap(), None);

    let third = talk(&sessions, &[(PHRASE, 1)], 60);
    let changed = service.refresh().unwrap();

    assert_eq!(changed, Some(third));
    let all = targets(&sessions);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].2, Some(i64::try_from(third).unwrap()));
    assert_eq!(all[1].0, OTHER);
    assert_eq!(all[1].2, None);
    assert!(mistake(&sessions, PHRASE).4.is_some());
    assert!(mistake(&sessions, OTHER).4.is_none());
}

#[test]
fn short_conversations_and_loud_ones_decide_the_streak() {
    let sessions = SessionStore::default();
    heavy_start(&sessions);
    let service = service(
        &sessions,
        Arc::new(ScriptedJudge::answering(crutch_replies())),
    );
    service.refresh().unwrap();

    talk(&sessions, &[], 60);
    talk(&sessions, &[(PHRASE, 5)], 10);
    talk(&sessions, &[], 60);
    assert_eq!(service.refresh().unwrap(), None);
    talk(&sessions, &[(PHRASE, 4)], 60);
    talk(&sessions, &[], 60);
    talk(&sessions, &[], 60);
    assert_eq!(service.refresh().unwrap(), None);
    talk(&sessions, &[], 60);

    assert!(service.refresh().unwrap().is_some());
    assert!(targets(&sessions)[0].2.is_some());
}

#[test]
fn the_card_of_the_conversation_that_chose_the_target_shows_it_with_the_own_sentence() {
    let sessions = SessionStore::default();
    for _ in 0..2 {
        talk(&sessions, &[(PHRASE, 3)], 60);
    }
    let chosen = seed_session(
        &sessions,
        &[
            format!("I think {PHRASE} food, I get hungry."),
            PHRASE.to_string(),
            PHRASE.to_string(),
            filler(60),
        ],
        "conversation",
        false,
        true,
    );
    let service = service(
        &sessions,
        Arc::new(ScriptedJudge::answering(crutch_replies())),
    );
    service.refresh().unwrap();

    let card = service.card(chosen).unwrap().unwrap();

    assert_eq!(card.phrase, PHRASE);
    assert_eq!(card.in_session, 3);
    assert_eq!(card.trend, [3, 3, 3]);
    assert_eq!(card.replacements, ["talking about", "when it comes to"]);
    assert_eq!(card.why, "It sounds like a script.");
    assert_eq!(card.calm_conversations, 0);
    assert_eq!(card.calm_needed, 3);
    assert!(!card.is_done);
    assert_eq!(card.since.len(), 10);
    let example = card.example.unwrap();
    assert_eq!(example.before, "I think ");
    assert_eq!(example.said_phrase, PHRASE);
    assert_eq!(example.replacement, "talking about");
    assert_eq!(example.after, " food, I get hungry");
}

#[test]
fn a_conversation_without_the_phrase_shows_zero_uses_and_a_calm_step() {
    let sessions = SessionStore::default();
    heavy_start(&sessions);
    let service = service(
        &sessions,
        Arc::new(ScriptedJudge::answering(crutch_replies())),
    );
    service.refresh().unwrap();
    let calm = talk(&sessions, &[], 60);

    let card = service.card(calm).unwrap().unwrap();

    assert_eq!(card.in_session, 0);
    assert_eq!(card.trend, [3, 3, 3, 0]);
    assert!(card.example.is_none());
    assert_eq!(card.calm_conversations, 1);
    assert!(!card.is_done);
}

#[test]
fn the_conversation_that_completed_the_target_is_done_and_later_ones_show_the_next_target() {
    let sessions = SessionStore::default();
    for _ in 0..3 {
        talk(&sessions, &[(PHRASE, 3), (OTHER, 2)], 60);
    }
    let judge = Arc::new(ScriptedJudge::answering(vec![
        crutch_json(PHRASE, &["talking about", "when it comes to"]),
        crutch_json(OTHER, &["like that", "this kind of thing"]),
    ]));
    let service = service(&sessions, judge);
    service.refresh().unwrap();
    let first = talk(&sessions, &[], 60);
    let second = talk(&sessions, &[], 60);
    let third = talk(&sessions, &[], 60);
    service.refresh().unwrap();

    let done = service.card(third).unwrap().unwrap();
    let before = service.card(second).unwrap().unwrap();
    let next = talk(&sessions, &[(OTHER, 2)], 60);
    let following = service.card(next).unwrap().unwrap();

    assert!(done.is_done);
    assert_eq!(done.phrase, PHRASE);
    assert_eq!(done.calm_conversations, 3);
    assert!(!before.is_done);
    assert_eq!(before.calm_conversations, 2);
    assert_eq!(service.card(first).unwrap().unwrap().calm_conversations, 1);
    assert_eq!(following.phrase, OTHER);
    assert_eq!(following.in_session, 2);
}

#[test]
fn no_card_for_unfinished_practice_retelling_or_earlier_conversations() {
    let sessions = SessionStore::default();
    let early = talk(&sessions, &[(PHRASE, 3)], 60);
    for _ in 0..2 {
        talk(&sessions, &[(PHRASE, 3)], 60);
    }
    let service = service(
        &sessions,
        Arc::new(ScriptedJudge::answering(crutch_replies())),
    );
    service.refresh().unwrap();
    let answers = [PHRASE.to_string(), filler(60)];
    let unfinished = seed_session(&sessions, &answers, "conversation", false, false);
    let practice = seed_session(&sessions, &answers, "conversation", true, true);
    let retelling = seed_session(&sessions, &answers, "retelling", false, true);

    assert!(service.card(early).unwrap().is_none());
    assert!(service.card(unfinished).unwrap().is_none());
    assert!(service.card(practice).unwrap().is_none());
    assert!(service.card(retelling).unwrap().is_none());
    assert!(service.card(9_999).unwrap().is_none());
}

#[test]
fn chunks_below_the_first_dozen_are_judged_on_the_next_refresh() {
    let sessions = SessionStore::default();
    let chunks: Vec<String> = (0..13).map(|n| format!("q{n} r{n} s{n}")).collect();
    let said: Vec<(&str, usize)> = chunks.iter().map(|chunk| (chunk.as_str(), 2)).collect();
    for _ in 0..3 {
        talk(&sessions, &said, 60);
    }
    let naturals = |range: std::ops::Range<usize>| {
        Ok(
            serde_json::json!({ "verdicts": chunks[range].iter().map(|chunk| natural_json(chunk)).collect::<Vec<_>>() }),
        )
    };
    let judge = Arc::new(ScriptedJudge::with(vec![naturals(0..13), naturals(0..13)]));
    let service = service(&sessions, judge.clone());

    service.refresh().unwrap();
    service.refresh().unwrap();

    let asked = judge.asked.lock().unwrap();
    assert_eq!(asked[0].len(), 12);
    assert_eq!(asked[1].len(), 1);
}

fn connector_targets(sessions: &SessionStore) -> Vec<(String, i64, Option<i64>)> {
    sessions
        .with_connection(|connection| {
            let mut statement = connection.prepare(
                "SELECT word, from_session_id, done_session_id FROM connector_targets ORDER BY id",
            )?;
            let rows =
                statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .unwrap_or_default()
}

fn id(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(0)
}

fn linking(sessions: &SessionStore, uses: usize) -> u64 {
    talk(sessions, &[("However, it works", uses)], 60)
}

#[test]
fn the_first_conversation_starts_the_first_connector() {
    let sessions = SessionStore::default();
    let first = talk(&sessions, &[], 60);
    let judge = Arc::new(ScriptedJudge::default());
    let service = connector_service(&sessions, judge);

    assert_eq!(service.refresh().unwrap(), Some(first));

    assert_eq!(
        connector_targets(&sessions),
        [("however".to_string(), id(first), None)]
    );
    assert_eq!(service.refresh().unwrap(), None);
    assert_eq!(connector_targets(&sessions).len(), 1);
}

#[test]
fn the_least_used_connector_is_chosen_for_the_first_target() {
    let sessions = SessionStore::default();
    talk(&sessions, &[("However, it works", 2)], 60);
    let service = connector_service(&sessions, Arc::new(ScriptedJudge::default()));

    service.refresh().unwrap();

    assert_eq!(connector_targets(&sessions)[0].0, "instead");
}

#[test]
fn three_conversations_with_the_word_twice_complete_it_and_the_next_one_follows() {
    let sessions = SessionStore::default();
    let first = linking(&sessions, 0);
    let service = connector_service(&sessions, Arc::new(ScriptedJudge::default()));
    service.refresh().unwrap();
    linking(&sessions, 2);
    linking(&sessions, 1);
    linking(&sessions, 2);
    linking(&sessions, 3);
    assert_eq!(service.refresh().unwrap(), None);
    let fifth = linking(&sessions, 2);

    let changed = service.refresh().unwrap();

    assert_eq!(changed, Some(fifth));
    assert_eq!(
        connector_targets(&sessions),
        [("however".to_string(), id(first), Some(id(fifth)))]
    );
    service.refresh().unwrap();
    assert_eq!(connector_targets(&sessions)[1].0, "instead");
}

#[test]
fn the_connector_card_follows_the_target_and_is_empty_for_other_conversations() {
    let sessions = SessionStore::default();
    let early = linking(&sessions, 0);
    let service = connector_service(&sessions, Arc::new(ScriptedJudge::default()));
    service.refresh().unwrap();
    let second = linking(&sessions, 2);
    let unfinished = seed_session(&sessions, &[filler(60)], "conversation", false, false);

    let card = service.connector_card(second).unwrap().unwrap();

    assert_eq!(card.word, "however");
    assert_eq!(card.in_session, 2);
    assert_eq!(card.trend, [0, 2]);
    assert_eq!(card.streak, 1);
    assert!(!card.is_done);
    assert!(service.connector_card(unfinished).unwrap().is_none());
    assert!(service.connector_card(early - 1).unwrap().is_none());
}

#[test]
fn the_longest_answer_is_shaped_saved_once_and_never_asked_again() {
    let sessions = SessionStore::default();
    let latest = talk(&sessions, &[], 60);
    let judge = Arc::new(ScriptedJudge::default().shaping(vec![Ok(shape_json())]));
    let service = service(&sessions, judge.clone());

    assert_eq!(service.refresh().unwrap(), Some(latest));
    assert_eq!(service.refresh().unwrap(), None);

    assert_eq!(judge.shape_calls(), 1);
    let shape = service.answer_shape(latest).unwrap().unwrap();
    assert_eq!(shape.sequence, 1);
    assert_eq!(shape.question, "Q?");
    assert_eq!(shape.summary, "You gave a clear point but no example.");
    assert_eq!(shape.reshaped.len(), 4);
}

#[test]
fn a_failing_or_invalid_shape_leaves_no_row_and_the_next_refresh_asks_again() {
    let sessions = SessionStore::default();
    let latest = talk(&sessions, &[], 60);
    let judge = Arc::new(ScriptedJudge::default().shaping(vec![
        Err(CrutchError::JudgeFailed),
        Ok(serde_json::json!({ "summary": "x" })),
        Ok(shape_json()),
    ]));
    let service = service(&sessions, judge.clone());

    assert_eq!(service.refresh().unwrap(), None);
    assert!(service.answer_shape(latest).unwrap().is_none());
    assert_eq!(service.refresh().unwrap(), None);
    assert!(service.answer_shape(latest).unwrap().is_none());
    assert_eq!(service.refresh().unwrap(), Some(latest));

    assert_eq!(judge.shape_calls(), 3);
    assert!(service.answer_shape(latest).unwrap().is_some());
}

#[test]
fn a_conversation_without_a_long_answer_is_not_shaped() {
    let sessions = SessionStore::default();
    talk(&sessions, &[], 30);
    let judge = Arc::new(ScriptedJudge::default().shaping(vec![Ok(shape_json())]));

    service(&sessions, judge.clone()).refresh().unwrap();

    assert_eq!(judge.shape_calls(), 0);
}
