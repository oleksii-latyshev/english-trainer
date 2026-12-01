use super::ports::Clock;
use super::{SayBetterService, SessionReviewStore};
use crate::conversation::SessionStore;
use crate::providers::{TurnFeedback, Upgrade, WordToTake};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

pub const NOON: i64 = 1_791_460_800_000;
pub const DAY: i64 = 86_400_000;

pub struct FixedClock(pub AtomicI64);

impl Clock for FixedClock {
    fn now_ms(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}

pub struct Harness {
    pub sessions: SessionStore,
    pub clock: Arc<FixedClock>,
    pub service: SayBetterService,
}

pub fn harness() -> Harness {
    let sessions = SessionStore::default();
    let clock = Arc::new(FixedClock(AtomicI64::new(NOON)));
    let service = SayBetterService::new(
        Arc::new(SessionReviewStore::new(sessions.clone())),
        clock.clone(),
    );
    Harness {
        sessions,
        clock,
        service,
    }
}

impl Harness {
    pub fn move_days(&self, days: i64) {
        self.clock.0.fetch_add(days * DAY, Ordering::SeqCst);
    }

    pub fn add_answer(&self, days_ago: i64, question: &str, said: &str, phrase: &str) -> u64 {
        self.add_answer_with_findings(days_ago, question, said, phrase, 0)
    }

    pub fn add_answer_with_findings(
        &self,
        days_ago: i64,
        question: &str,
        said: &str,
        phrase: &str,
        findings: usize,
    ) -> u64 {
        let started = NOON - days_ago * DAY;
        let session_id = self
            .sessions
            .with_connection(|connection| {
                connection.execute(
                    "INSERT INTO sessions (mode, scenario, started_at, ended_at, opening_question)
                     VALUES ('conversation', 'free', ?1, ?1, ?2)",
                    rusqlite::params![started, question],
                )?;
                Ok::<i64, rusqlite::Error>(connection.last_insert_rowid())
            })
            .expect("session seeds");
        let session_id = u64::try_from(session_id).expect("positive id");
        self.add_turn(session_id, 1, said, phrase, findings);
        session_id
    }

    pub fn add_turn(
        &self,
        session_id: u64,
        sequence: i64,
        said: &str,
        phrase: &str,
        findings: usize,
    ) {
        let feedback = TurnFeedback {
            upgrades: (0..findings)
                .map(|index| Upgrade {
                    original: format!("original {index}"),
                    improved: format!("improved {index}"),
                    explanation: "explanation".into(),
                })
                .collect(),
            b2_rewrite: format!("I {phrase} on this."),
            words_to_take: vec![WordToTake {
                phrase: phrase.into(),
                meaning: "meaning".into(),
                example: "example".into(),
            }],
            ..TurnFeedback::default()
        };
        let encoded = serde_json::to_string(&feedback).expect("feedback encodes");
        let id = i64::try_from(session_id).expect("small id");
        self.sessions
            .with_connection(|connection| {
                connection.execute(
                    "INSERT INTO turns (session_id, sequence, user_transcript, assistant_reply, assistant_question, created_at)
                     VALUES (?1, ?2, ?3, 'Reply.', 'Next?', 0)",
                    rusqlite::params![id, sequence, said],
                )?;
                connection.execute(
                    "INSERT INTO turn_feedback (session_id, sequence, feedback_json) VALUES (?1, ?2, ?3)",
                    rusqlite::params![id, sequence, encoded],
                )
            })
            .expect("turn seeds");
    }

    pub fn add_win(&self, session_id: u64) {
        let id = i64::try_from(session_id).expect("small id");
        self.sessions
            .with_connection(|connection| {
                connection.execute(
                    "INSERT INTO learning_usage_events
                        (item_type, item_id, session_id, sequence, origin, original_turn_time, outcome, exact_excerpt, confidence, created_at)
                     VALUES ('phrase', 1, ?1, 1, 'review', 0, 'correct', 'x', 1.0, 0)",
                    [id],
                )
            })
            .expect("win seeds");
    }
}
