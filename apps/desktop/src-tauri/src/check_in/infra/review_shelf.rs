use crate::check_in::{
    error::CheckInError,
    ports::{ReviewShelf, SelfTalkCoach},
    self_talk::{review_key, self_talk_prompt, SelfTalkFix, SCHEMA},
};
use crate::conversation::SessionStore;
use crate::providers::run_background_json;
use rusqlite::{params, Connection};
use serde_json::Value;
use std::sync::Arc;

pub struct ClaudeSelfTalkCoach;

impl SelfTalkCoach for ClaudeSelfTalkCoach {
    fn find_fixes(&self, transcript: &str, native_language: &str) -> Result<Value, CheckInError> {
        run_background_json(&self_talk_prompt(transcript, native_language), SCHEMA)
            .map_err(|_| CheckInError::CoachFailed)
    }
}

pub struct SessionReviewShelf {
    sessions: SessionStore,
    lessons_due: Arc<dyn Fn() + Send + Sync>,
}

impl SessionReviewShelf {
    pub fn new(sessions: SessionStore, lessons_due: Arc<dyn Fn() + Send + Sync>) -> Self {
        Self {
            sessions,
            lessons_due,
        }
    }
}

fn keep_fix(connection: &Connection, fix: &SelfTalkFix, now_ms: i64) -> rusqlite::Result<usize> {
    connection.execute(
        "INSERT INTO mistakes (normalized_key, category, original_example, corrected_example,
             explanation, last_seen_at, next_review_at, status)
         VALUES (?1, 'self_talk', ?2, ?3, ?4, ?5, ?5, 'new')
         ON CONFLICT(normalized_key) DO UPDATE SET
             times_seen = times_seen + 1,
             last_seen_at = excluded.last_seen_at",
        params![review_key(fix), fix.said, fix.better, fix.why, now_ms],
    )
}

impl ReviewShelf for SessionReviewShelf {
    fn native_language(&self) -> Result<String, CheckInError> {
        self.sessions
            .translation_settings()
            .map(|settings| settings.native_language)
            .map_err(CheckInError::storage("read the language for"))
    }

    fn keep(&self, fixes: &[SelfTalkFix], now_ms: i64) -> Result<(), CheckInError> {
        if fixes.is_empty() {
            return Ok(());
        }
        self.sessions
            .with_connection(|connection| {
                let transaction = connection.transaction()?;
                for fix in fixes {
                    keep_fix(&transaction, fix, now_ms)?;
                }
                transaction.commit()
            })
            .map_err(CheckInError::storage("save self-talk fixes for"))?;
        (self.lessons_due)();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mistakes::domain::lesson::ContrastLine;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn fix(said: &str, better: &str) -> SelfTalkFix {
        SelfTalkFix {
            said: said.into(),
            better: better.into(),
            why: "You explain something to someone.".into(),
            contrast: vec![
                ContrastLine {
                    label: "Use".into(),
                    sentence: better.into(),
                },
                ContrastLine {
                    label: "Not".into(),
                    sentence: said.into(),
                },
            ],
            calque: None,
        }
    }

    fn shelf() -> (SessionStore, SessionReviewShelf, Arc<AtomicUsize>) {
        let sessions = SessionStore::default();
        let kicks = Arc::new(AtomicUsize::new(0));
        let counter = kicks.clone();
        let shelf = SessionReviewShelf::new(
            sessions.clone(),
            Arc::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            }),
        );
        (sessions, shelf, kicks)
    }

    type Row = (String, String, String, String, i64, i64, i64, String);

    fn rows(sessions: &SessionStore) -> Vec<Row> {
        sessions
            .with_connection(|connection| {
                let mut statement = connection.prepare(
                    "SELECT normalized_key, category, original_example, corrected_example,
                            times_seen, last_seen_at, next_review_at, status
                     FROM mistakes ORDER BY id",
                )?;
                let rows = statement.query_map([], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                    ))
                })?;
                rows.collect::<rusqlite::Result<Vec<Row>>>()
            })
            .unwrap()
    }

    #[test]
    fn fixes_become_mistakes_due_now_and_wake_the_lesson_worker() {
        let (sessions, shelf, kicks) = shelf();
        shelf
            .keep(
                &[
                    fix("I explain the team", "I explain to the team"),
                    fix("deploy it on staging", "deploy it to staging"),
                ],
                1_000,
            )
            .unwrap();
        let saved = rows(&sessions);
        assert_eq!(saved.len(), 2);
        assert_eq!(
            saved[0],
            (
                "self_talk:i explain the team".to_string(),
                "self_talk".to_string(),
                "I explain the team".to_string(),
                "I explain to the team".to_string(),
                1,
                1_000,
                1_000,
                "new".to_string()
            )
        );
        assert_eq!(kicks.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn the_same_fix_again_counts_as_seen_twice_instead_of_a_second_card() {
        let (sessions, shelf, _) = shelf();
        shelf
            .keep(&[fix("I explain the team", "I explain to the team")], 1_000)
            .unwrap();
        shelf
            .keep(
                &[fix("I explain the team.", "I explain to the team")],
                5_000,
            )
            .unwrap();
        let saved = rows(&sessions);
        assert_eq!(saved.len(), 1);
        assert_eq!((saved[0].4, saved[0].5, saved[0].6), (2, 5_000, 1_000));
    }

    #[test]
    fn nothing_to_keep_writes_nothing_and_wakes_nobody() {
        let (sessions, shelf, kicks) = shelf();
        shelf.keep(&[], 1_000).unwrap();
        assert!(rows(&sessions).is_empty());
        assert_eq!(kicks.load(Ordering::SeqCst), 0);
    }
}
