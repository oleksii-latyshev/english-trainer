use super::domain::prompt::JudgeRequest;
use super::domain::shape::ShapeSource;
use super::error::CrutchError;
use super::ports::CrutchJudge;
use crate::conversation::SessionStore;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

pub const NOW: i64 = 1_791_460_800_000;

static NEXT_WORD: AtomicUsize = AtomicUsize::new(0);

pub fn filler(words: usize) -> String {
    (0..words)
        .map(|_| format!("w{}", NEXT_WORD.fetch_add(1, Ordering::Relaxed)))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn seed_session(
    sessions: &SessionStore,
    answers: &[String],
    mode: &str,
    is_mistake_practice: bool,
    is_finished: bool,
) -> u64 {
    let id = sessions
        .with_connection(|connection| {
            connection.execute(
                "INSERT INTO sessions (mode, scenario, started_at, ended_at, opening_question, is_mistake_practice)
                 VALUES (?1, 'free', ?2, ?3, 'Q?', ?4)",
                rusqlite::params![mode, NOW, is_finished.then_some(NOW), is_mistake_practice],
            )?;
            let id = connection.last_insert_rowid();
            for (index, answer) in answers.iter().enumerate() {
                connection.execute(
                    "INSERT INTO turns (session_id, sequence, user_transcript, assistant_reply, assistant_question, created_at)
                     VALUES (?1, ?2, ?3, 'Reply.', ?4, ?5)",
                    rusqlite::params![id, i64::try_from(index + 1).unwrap_or(0), answer, format!("Question {}?", index + 1), NOW],
                )?;
            }
            Ok::<i64, rusqlite::Error>(id)
        })
        .unwrap_or(0);
    u64::try_from(id).unwrap_or(0)
}

pub fn talk(sessions: &SessionStore, said: &[(&str, usize)], filler_words: usize) -> u64 {
    let mut answers: Vec<String> = said
        .iter()
        .flat_map(|(phrase, times)| std::iter::repeat_n((*phrase).to_string(), *times))
        .collect();
    answers.push(filler(filler_words));
    seed_session(sessions, &answers, "conversation", false, true)
}

pub fn crutch_json(phrase: &str, replacements: &[&str]) -> Value {
    json!({
        "phrase": phrase,
        "kind": "crutch",
        "why": "It sounds like a script.",
        "situation": "when you introduce a topic",
        "replacements": replacements
    })
}

pub fn natural_json(phrase: &str) -> Value {
    json!({
        "phrase": phrase,
        "kind": "natural",
        "why": "",
        "situation": "",
        "replacements": []
    })
}

#[derive(Default)]
pub struct ScriptedJudge {
    replies: Mutex<Vec<Result<Value, CrutchError>>>,
    pub asked: Mutex<Vec<Vec<JudgeRequest>>>,
    shape_replies: Mutex<Vec<Result<Value, CrutchError>>>,
    pub shaped: Mutex<Vec<ShapeSource>>,
}

impl ScriptedJudge {
    pub fn with(replies: Vec<Result<Value, CrutchError>>) -> Self {
        Self {
            replies: Mutex::new(replies),
            asked: Mutex::default(),
            shape_replies: Mutex::default(),
            shaped: Mutex::default(),
        }
    }

    pub fn shaping(self, replies: Vec<Result<Value, CrutchError>>) -> Self {
        if let Ok(mut shape_replies) = self.shape_replies.lock() {
            *shape_replies = replies;
        }
        self
    }

    pub fn shape_calls(&self) -> usize {
        self.shaped.lock().map_or(0, |shaped| shaped.len())
    }

    pub fn answering(verdicts: Vec<Value>) -> Self {
        Self::with(vec![Ok(json!({ "verdicts": verdicts }))])
    }

    pub fn calls(&self) -> usize {
        self.asked.lock().map_or(0, |asked| asked.len())
    }
}

impl CrutchJudge for ScriptedJudge {
    fn judge(&self, requests: &[JudgeRequest], _: &str) -> Result<Value, CrutchError> {
        if let Ok(mut asked) = self.asked.lock() {
            asked.push(requests.to_vec());
        }
        let mut replies = self.replies.lock().map_err(|_| CrutchError::JudgeFailed)?;
        if replies.is_empty() {
            return Err(CrutchError::JudgeFailed);
        }
        replies.remove(0)
    }

    fn shape(&self, source: &ShapeSource) -> Result<Value, CrutchError> {
        if let Ok(mut shaped) = self.shaped.lock() {
            shaped.push(source.clone());
        }
        let mut replies = self
            .shape_replies
            .lock()
            .map_err(|_| CrutchError::JudgeFailed)?;
        if replies.is_empty() {
            return Err(CrutchError::JudgeFailed);
        }
        replies.remove(0)
    }
}

pub fn shape_json() -> Value {
    json!({
        "ratings": [
            {"part": "point", "status": "present"},
            {"part": "reason", "status": "weak"},
            {"part": "example", "status": "missing"},
            {"part": "wrap_up", "status": "missing"}
        ],
        "summary": "You gave a clear point but no example.",
        "reshaped": [
            {"part": "point", "text": "I prefer mornings."},
            {"part": "reason", "text": "I am calm, which helps me think."},
            {"part": "example", "text": "Last week I finished a report by nine."},
            {"part": "wrap_up", "text": "So mornings work best for me."}
        ]
    })
}
