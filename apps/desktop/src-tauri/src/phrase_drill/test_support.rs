use super::domain::content::{DrillContent, GapSentence, RawBatch, RawBuild, RawDrill, RawGap};
use super::domain::phrase::DrillPhrase;
use super::domain::run::DrillState;
use super::error::{DrillProviderError, PhraseDrillError};
use super::ports::{Clock, DrillKick, DrillNotifier, DrillProvider, PhraseTranslator};
use crate::conversation::SessionStore;
use crate::learning::normalize_phrase;
use crate::providers::{Gap, TurnFeedback, WordToTake};
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::Mutex;

pub const NOW: i64 = 1_791_460_800_000;
pub const DAY: i64 = 86_400_000;

pub struct FixedClock(pub AtomicI64);

impl FixedClock {
    pub fn at(now_ms: i64) -> Self {
        Self(AtomicI64::new(now_ms))
    }
}

impl Clock for FixedClock {
    fn now_ms(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}

#[derive(Default)]
pub struct RecordingNotifier(pub Mutex<Vec<(u64, DrillState)>>);

impl DrillNotifier for RecordingNotifier {
    fn changed(&self, session_id: u64, state: DrillState) {
        if let Ok(mut events) = self.0.lock() {
            events.push((session_id, state));
        }
    }
}

impl RecordingNotifier {
    pub fn events(&self) -> Vec<(u64, DrillState)> {
        self.0
            .lock()
            .map(|events| events.clone())
            .unwrap_or_default()
    }
}

#[derive(Default)]
pub struct CountingKick(pub AtomicUsize);

impl DrillKick for CountingKick {
    fn kick(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

pub type Reply = Result<RawBatch, DrillProviderError>;

#[derive(Default)]
pub struct ScriptedProvider {
    replies: Mutex<Vec<Reply>>,
    pub requests: Mutex<Vec<Vec<DrillPhrase>>>,
}

impl ScriptedProvider {
    pub fn with(replies: Vec<Reply>) -> Self {
        Self {
            replies: Mutex::new(replies),
            requests: Mutex::default(),
        }
    }

    pub fn call_count(&self) -> usize {
        self.requests.lock().map_or(0, |requests| requests.len())
    }
}

impl DrillProvider for ScriptedProvider {
    fn generate(&self, phrases: &[DrillPhrase]) -> Reply {
        if let Ok(mut requests) = self.requests.lock() {
            requests.push(phrases.to_vec());
        }
        let mut replies = self
            .replies
            .lock()
            .map_err(|_| DrillProviderError::Failed)?;
        if replies.is_empty() {
            return Err(DrillProviderError::Failed);
        }
        replies.remove(0)
    }
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(ToString::to_string).collect()
}

pub fn good_drill() -> RawDrill {
    RawDrill {
        phrase: "stand out".into(),
        meaning: "To be easy to notice because you are better or different.".into(),
        when: "Use it when someone or something is clearly better than the others.".into(),
        not_when: "Not for being tall or far away. Say stick out for that.".into(),
        examples: strings(&[
            "Her design really stood out at the meeting.",
            "Small teams need people who stand out.",
            "Bright colours stand out on a dark page.",
        ]),
        forms: strings(&["stands out", "stood out", "standing out"]),
        gap: RawGap {
            before: "Your report will".into(),
            answer: "stand out".into(),
            after: "from the others.".into(),
        },
        question: "What helps a new colleague get noticed quickly?".into(),
        pattern: String::new(),
        collocations: Vec::new(),
        better: String::new(),
        build: RawBuild {
            sentence: "My short demo made our team stand out.".into(),
            accepted: Vec::new(),
            distractors: strings(&["up"]),
        },
    }
}

pub fn good_content() -> DrillContent {
    let raw = good_drill();
    DrillContent {
        meaning: raw.meaning,
        when: raw.when,
        not_when: raw.not_when,
        examples: raw.examples,
        forms: strings(&["stand out", "stands out", "stood out", "standing out"]),
        gap: GapSentence {
            before: raw.gap.before,
            answer: raw.gap.answer,
            after: raw.gap.after,
        },
        question: raw.question,
        pattern: None,
        collocations: Vec::new(),
        better: None,
        build: None,
    }
}

pub fn drill_for(phrase: &str) -> RawDrill {
    RawDrill {
        phrase: phrase.into(),
        examples: vec![
            format!("My boss said {phrase} is useful."),
            format!("We talked about {phrase} today."),
        ],
        forms: Vec::new(),
        gap: RawGap {
            before: "Today I will".into(),
            answer: phrase.into(),
            after: "again.".into(),
        },
        question: "What did you talk about at work today?".into(),
        ..good_drill()
    }
}

pub fn batch_for(phrases: &[&str]) -> Reply {
    Ok(RawBatch {
        drills: phrases.iter().map(|phrase| drill_for(phrase)).collect(),
    })
}

pub fn drill_phrase(text: &str) -> DrillPhrase {
    DrillPhrase {
        key: normalize_phrase(text),
        phrase: text.into(),
        meaning: "meaning".into(),
        said: None,
        position: 0,
    }
}

pub struct Seeded {
    pub session_id: u64,
}

pub fn seed_session(
    sessions: &SessionStore,
    started_at: i64,
    is_finished: bool,
    phrases: &[&str],
) -> Seeded {
    let ended = is_finished.then_some(started_at);
    let session_id = sessions
        .with_connection(|connection| {
            connection
                .execute(
                    "INSERT INTO sessions (mode, scenario, started_at, ended_at, opening_question)
                     VALUES ('conversation', 'free', ?1, ?2, 'Q?')",
                    rusqlite::params![started_at, ended],
                )
                .map(|_| connection.last_insert_rowid())
        })
        .unwrap_or(0);
    let feedback = TurnFeedback {
        words_to_take: phrases
            .iter()
            .map(|phrase| WordToTake {
                phrase: (*phrase).into(),
                meaning: "meaning".into(),
                example: "example".into(),
            })
            .collect(),
        gaps: phrases
            .iter()
            .map(|phrase| Gap {
                original: "very good".into(),
                word: (*phrase).into(),
                meaning: "meaning".into(),
            })
            .collect(),
        ..TurnFeedback::default()
    };
    let encoded = serde_json::to_string(&feedback).unwrap_or_default();
    sessions
        .with_connection(|connection| {
            connection.execute(
                "INSERT INTO turns (session_id, sequence, user_transcript, assistant_reply, assistant_question, created_at)
                 VALUES (?1, 1, 'I did very good work', 'Reply.', 'Next?', ?2)",
                rusqlite::params![session_id, started_at],
            )?;
            connection.execute(
                "INSERT INTO turn_feedback (session_id, sequence, feedback_json) VALUES (?1, 1, ?2)",
                rusqlite::params![session_id, encoded],
            )
        })
        .unwrap_or(0);
    Seeded {
        session_id: u64::try_from(session_id).unwrap_or(0),
    }
}

pub fn drill_status(sessions: &SessionStore, session_id: u64, key: &str) -> Option<String> {
    sessions
        .with_connection(|connection| {
            connection.query_row(
                "SELECT status FROM phrase_drills WHERE session_id = ?1 AND phrase_key = ?2",
                rusqlite::params![i64::try_from(session_id).unwrap_or(0), key],
                |row| row.get(0),
            )
        })
        .ok()
}

pub struct FakeTranslator {
    pub language: Mutex<String>,
    pub calls: Mutex<Vec<(String, String, String)>>,
    pub failing: bool,
}

impl FakeTranslator {
    pub fn into(language: &str) -> Self {
        Self {
            language: Mutex::new(language.to_string()),
            calls: Mutex::new(Vec::new()),
            failing: false,
        }
    }

    pub fn failing() -> Self {
        Self {
            failing: true,
            ..Self::into("ru")
        }
    }

    pub fn call_count(&self) -> usize {
        self.calls.lock().map_or(0, |calls| calls.len())
    }
}

impl PhraseTranslator for FakeTranslator {
    fn native_language(&self) -> Result<String, PhraseDrillError> {
        Ok(self
            .language
            .lock()
            .map(|language| language.clone())
            .unwrap_or_default())
    }

    fn translate(
        &self,
        phrase: &str,
        context: &str,
        native_language: &str,
    ) -> Result<String, PhraseDrillError> {
        if self.failing {
            return Err(PhraseDrillError::Translation(
                crate::translation::TranslationError::new(
                    crate::translation::TranslationErrorCode::Unavailable,
                    "Phrase translation is not available on this computer yet.",
                ),
            ));
        }
        if let Ok(mut calls) = self.calls.lock() {
            calls.push((
                phrase.to_string(),
                context.to_string(),
                native_language.to_string(),
            ));
        }
        Ok(format!("{native_language}: {phrase}"))
    }
}
