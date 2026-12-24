use crate::conversation::SessionStore;
use crate::crutches::CrutchService;
use crate::daily_phrases::domain::candidate::{drill_source, Candidate};
use crate::daily_phrases::domain::material::PhraseSource;
use crate::daily_phrases::error::DailyPhrasesError;
use crate::daily_phrases::ports::PhraseSources;
use crate::learning::normalize_phrase;
use crate::mistakes::domain::lock_in::LockInItem;
use crate::mistakes::SessionMistakeStore;
use crate::phrase_drill::DrillContent;
use rusqlite::{Connection, OptionalExtension};
use std::collections::HashMap;

const LOOK_BACK_MS: i64 = 14 * 86_400_000;
const MAX_CALQUE_WORDS: usize = 6;

pub struct ContextPhraseSources {
    sessions: SessionStore,
    mistakes: SessionMistakeStore,
    crutches: CrutchService,
}

impl ContextPhraseSources {
    pub fn new(
        sessions: SessionStore,
        mistakes: SessionMistakeStore,
        crutches: CrutchService,
    ) -> Self {
        Self {
            sessions,
            mistakes,
            crutches,
        }
    }

    fn query<T>(
        &self,
        what: &'static str,
        work: impl FnOnce(&mut Connection) -> rusqlite::Result<T>,
    ) -> Result<T, DailyPhrasesError> {
        self.sessions
            .with_connection(work)
            .map_err(|error| DailyPhrasesError::source(what)(Box::new(error)))
    }

    fn drill_candidates(&self, since_ms: i64) -> Result<Vec<Candidate>, DailyPhrasesError> {
        let drills = self.query("drills", |connection| ready_drills(connection, since_ms))?;
        let mut candidates = Vec::with_capacity(drills.len());
        let mut coaching: HashMap<u64, Vec<_>> = HashMap::new();
        for drill in drills {
            if let std::collections::hash_map::Entry::Vacant(slot) =
                coaching.entry(drill.session_id)
            {
                let dialogue = self
                    .sessions
                    .dialogue(drill.session_id)
                    .map_err(|error| DailyPhrasesError::source("conversation")(Box::new(error)))?;
                slot.insert(dialogue.coaching);
            }
            let states = coaching
                .get(&drill.session_id)
                .map_or(&[][..], Vec::as_slice);
            candidates.push(Candidate {
                source: drill_source(&drill.phrase, states),
                meaning: drill.content.meaning.clone(),
                phrase: drill.phrase,
                source_note: None,
                said: drill.said,
                better: None,
                question: None,
                session_id: Some(drill.session_id),
                drill: Some(drill.content),
            });
        }
        Ok(candidates)
    }

    fn crutch_candidates(
        &self,
        drills: &HashMap<String, DrillContent>,
    ) -> Result<Vec<Candidate>, DailyPhrasesError> {
        let Some((latest, question)) = self.query("conversation", latest_conversation)? else {
            return Ok(Vec::new());
        };
        let mut candidates = Vec::new();
        let card = self
            .crutches
            .card(latest)
            .map_err(|error| DailyPhrasesError::source("crutch phrase")(Box::new(error)))?;
        if let Some(card) = card.filter(|card| !card.is_done) {
            let said = card.example.as_ref().map(|example| {
                join_sentence(&example.before, &example.said_phrase, &example.after)
            });
            let better = card.example.as_ref().map(|example| {
                join_sentence(&example.before, &example.replacement, &example.after)
            });
            let phrase = card
                .example
                .as_ref()
                .map(|example| example.replacement.clone())
                .or_else(|| card.replacements.first().cloned());
            if let Some(phrase) = phrase {
                candidates.push(Candidate {
                    source: PhraseSource::PlainWord,
                    source_note: Some(card.phrase.clone()),
                    said,
                    better,
                    meaning: card.why.clone(),
                    question: question.clone(),
                    session_id: Some(latest),
                    drill: drills.get(&normalize_phrase(&phrase)).cloned(),
                    phrase,
                });
            }
        }
        let connector = self
            .crutches
            .connector_card(latest)
            .map_err(|error| DailyPhrasesError::source("linking word")(Box::new(error)))?;
        if let Some(card) = connector.filter(|card| !card.is_done) {
            candidates.push(Candidate {
                source: PhraseSource::LinkingWord,
                source_note: None,
                said: None,
                better: Some(card.example.clone()),
                meaning: card.why.clone(),
                question,
                session_id: Some(latest),
                drill: drills.get(&normalize_phrase(&card.word)).cloned(),
                phrase: card.word,
            });
        }
        Ok(candidates)
    }

    fn calque_candidates(
        &self,
        since_ms: i64,
        now_ms: i64,
        drills: &HashMap<String, DrillContent>,
    ) -> Result<Vec<Candidate>, DailyPhrasesError> {
        let items = self
            .mistakes
            .recent_calques(since_ms, now_ms)
            .map_err(|error| DailyPhrasesError::source("calque")(Box::new(error)))?;
        Ok(items
            .iter()
            .filter_map(|item| calque_candidate(item, drills))
            .collect())
    }
}

impl PhraseSources for ContextPhraseSources {
    fn candidates(&self, now_ms: i64) -> Result<Vec<Candidate>, DailyPhrasesError> {
        let since = now_ms - LOOK_BACK_MS;
        let mut candidates = self.drill_candidates(since)?;
        let drills: HashMap<String, DrillContent> = candidates
            .iter()
            .rev()
            .filter_map(|candidate| {
                candidate
                    .drill
                    .clone()
                    .map(|content| (normalize_phrase(&candidate.phrase), content))
            })
            .collect();
        candidates.extend(self.calque_candidates(since, now_ms, &drills)?);
        candidates.extend(self.crutch_candidates(&drills)?);
        Ok(candidates)
    }
}

struct ReadyDrill {
    session_id: u64,
    phrase: String,
    said: Option<String>,
    content: DrillContent,
}

fn ready_drills(connection: &Connection, since_ms: i64) -> rusqlite::Result<Vec<ReadyDrill>> {
    let mut statement = connection.prepare(
        "SELECT d.session_id, d.phrase, d.said, d.content_json
         FROM phrase_drills d JOIN sessions s ON s.id = d.session_id
         WHERE d.status = 'ready' AND s.ended_at IS NOT NULL AND s.started_at >= ?1
         ORDER BY s.started_at DESC, d.position",
    )?;
    let rows = statement.query_map([since_ms], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
            row.get::<_, Option<String>>(3)?,
        ))
    })?;
    let mut drills = Vec::new();
    for row in rows {
        let (session_id, phrase, said, content) = row?;
        let content = content.and_then(|text| serde_json::from_str::<DrillContent>(&text).ok());
        if let Some(content) = content {
            drills.push(ReadyDrill {
                session_id: u64::try_from(session_id).unwrap_or(0),
                phrase,
                said,
                content,
            });
        }
    }
    Ok(drills)
}

fn latest_conversation(
    connection: &mut Connection,
) -> rusqlite::Result<Option<(u64, Option<String>)>> {
    let latest = connection
        .query_row(
            "SELECT id, opening_question FROM sessions WHERE ended_at IS NOT NULL
             ORDER BY id DESC LIMIT 1",
            [],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()?;
    Ok(latest.map(|(id, question)| {
        (
            u64::try_from(id).unwrap_or(0),
            Some(question).filter(|text| !text.trim().is_empty()),
        )
    }))
}

fn join_sentence(before: &str, middle: &str, after: &str) -> String {
    [before, middle, after]
        .iter()
        .map(|part| part.trim())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn calque_phrase(item: &LockInItem) -> Option<String> {
    let range = item.gaps.first()?;
    let words: Vec<&str> = item.corrected.split_whitespace().collect();
    let slice = words.get(range.start..range.end.min(words.len()))?;
    if slice.is_empty() || slice.len() > MAX_CALQUE_WORDS {
        return None;
    }
    let phrase = slice
        .join(" ")
        .trim_matches(|ch: char| !ch.is_alphanumeric())
        .to_string();
    (!phrase.is_empty()).then_some(phrase)
}

fn calque_candidate(
    item: &LockInItem,
    drills: &HashMap<String, DrillContent>,
) -> Option<Candidate> {
    let calque = item.calque.as_ref()?;
    let phrase = calque_phrase(item)?;
    Some(Candidate {
        source: PhraseSource::Calque,
        source_note: Some(calque.phrase.clone()),
        said: Some(item.said.clone()),
        better: Some(item.corrected.clone()),
        meaning: item.explanation.clone(),
        question: Some(item.question.clone()).filter(|text| !text.trim().is_empty()),
        session_id: None,
        drill: drills.get(&normalize_phrase(&phrase)).cloned(),
        phrase,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::calque::CalqueSource;
    use crate::mistakes::domain::lesson::WordRange;
    use crate::persistence::SessionDatabase;

    fn item(corrected: &str, start: usize, end: usize) -> LockInItem {
        LockInItem {
            mistake_id: 1,
            rule_key: None,
            question: "What did you do?".into(),
            said: "I made a decision wrong.".into(),
            corrected: corrected.into(),
            gaps: vec![WordRange { start, end }],
            accepted: Vec::new(),
            explanation: "We say make a mistake.".into(),
            contrast: Vec::new(),
            context: None,
            calque: Some(CalqueSource {
                phrase: "сделать ошибку".into(),
                language: "ru".into(),
            }),
            reason: None,
        }
    }

    #[test]
    fn the_calque_phrase_is_the_corrected_words_of_the_first_range() {
        assert_eq!(
            calque_phrase(&item("I made a mistake yesterday.", 1, 4)).as_deref(),
            Some("made a mistake")
        );
        assert_eq!(
            calque_phrase(&item("We took the risk.", 2, 4)).as_deref(),
            Some("the risk")
        );
    }

    #[test]
    fn an_empty_or_long_or_missing_range_gives_no_phrase() {
        assert_eq!(calque_phrase(&item("I made a mistake.", 2, 2)), None);
        assert_eq!(calque_phrase(&item("I made a mistake.", 9, 12)), None);
        assert_eq!(
            calque_phrase(&item("one two three four five six seven eight", 0, 7)),
            None
        );
        let mut none = item("I made a mistake.", 1, 3);
        none.gaps.clear();
        assert_eq!(calque_phrase(&none), None);
    }

    #[test]
    fn a_calque_candidate_carries_the_native_phrase_and_the_sentences() {
        let candidate =
            calque_candidate(&item("I made a mistake.", 1, 4), &HashMap::new()).unwrap();
        assert_eq!(candidate.source, PhraseSource::Calque);
        assert_eq!(candidate.phrase, "made a mistake");
        assert_eq!(candidate.source_note.as_deref(), Some("сделать ошибку"));
        assert_eq!(candidate.said.as_deref(), Some("I made a decision wrong."));
        assert_eq!(candidate.better.as_deref(), Some("I made a mistake."));
        assert_eq!(candidate.question.as_deref(), Some("What did you do?"));
        assert_eq!(candidate.drill, None);
    }

    #[test]
    fn a_mistake_without_a_calque_is_not_a_candidate() {
        let mut plain = item("I made a mistake.", 1, 4);
        plain.calque = None;
        assert_eq!(calque_candidate(&plain, &HashMap::new()), None);
    }

    #[test]
    fn the_example_sentences_are_joined_without_extra_spaces() {
        assert_eq!(
            join_sentence("It was ", "great", " today."),
            "It was great today."
        );
        assert_eq!(join_sentence("", "Great", "."), "Great .");
    }

    fn drill_json(phrase: &str) -> String {
        let content = crate::phrase_drill::test_content();
        let mut value = serde_json::to_value(content).unwrap();
        value["forms"] = serde_json::json!([phrase]);
        value.to_string()
    }

    #[test]
    fn only_ready_drills_of_recent_finished_conversations_are_read_newest_first() {
        let db = SessionDatabase::open_in_memory().unwrap();
        let connection = db.connection();
        for (id, started, ended) in [
            (1, 1_000, Some(1_000)),
            (2, 5_000, Some(5_000)),
            (3, 9_000, None::<i64>),
            (4, 9_500, Some(9_500)),
        ] {
            connection
                .execute(
                    "INSERT INTO sessions (id, mode, scenario, started_at, ended_at, opening_question)
                     VALUES (?1, 'conversation', 'free', ?2, ?3, 'Q?')",
                    rusqlite::params![id, started, ended],
                )
                .unwrap();
        }
        for (session, key, status, content) in [
            (1, "old", "ready", Some(drill_json("old"))),
            (2, "stand out", "ready", Some(drill_json("stand out"))),
            (2, "broken", "ready", Some("not json".to_string())),
            (2, "waiting", "pending", None),
            (3, "active", "ready", Some(drill_json("active"))),
            (4, "get by", "ready", Some(drill_json("get by"))),
        ] {
            connection
                .execute(
                    "INSERT INTO phrase_drills (session_id, phrase_key, position, phrase, said, status, content_json, updated_at)
                     VALUES (?1, ?2, 0, ?2, 'very good', ?3, ?4, 1)",
                    rusqlite::params![session, key, status, content],
                )
                .unwrap();
        }
        let drills = ready_drills(connection, 2_000).unwrap();
        let phrases: Vec<&str> = drills.iter().map(|drill| drill.phrase.as_str()).collect();
        assert_eq!(phrases, ["get by", "stand out"]);
        assert_eq!(drills[0].said.as_deref(), Some("very good"));
        assert_eq!(drills[1].session_id, 2);
    }
}
