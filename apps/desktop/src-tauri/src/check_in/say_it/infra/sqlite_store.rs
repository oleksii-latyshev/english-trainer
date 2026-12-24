use crate::check_in::say_it::domain::{
    prompt::{CachedPrompt, NewPrompt},
    targets::{Source, TargetKey, TargetKind},
};
use crate::check_in::say_it::error::SayItError;
use crate::check_in::say_it::ports::PromptStore;
use crate::conversation::SessionStore;
use crate::mistakes::domain::practice::InputKind;
use rusqlite::{params, Connection, Row};

pub struct SessionPromptStore {
    sessions: SessionStore,
}

impl SessionPromptStore {
    pub fn new(sessions: SessionStore) -> Self {
        Self { sessions }
    }

    fn run<T>(
        &self,
        operation: &'static str,
        work: impl FnOnce(&mut Connection) -> rusqlite::Result<T>,
    ) -> Result<T, SayItError> {
        self.sessions
            .with_connection(work)
            .map_err(SayItError::storage(operation))
    }
}

const COLUMNS: &str = "id, target_kind, card_id, rule_key, target, source, cue, native_language,
    english, used_wording, created_at";

fn key_of(card_id: Option<i64>, rule_key: Option<String>) -> Option<TargetKey> {
    match (card_id, rule_key) {
        (Some(id), _) => Some(TargetKey::Phrase(id as u64)),
        (None, Some(key)) => Some(TargetKey::Rule(key)),
        (None, None) => None,
    }
}

fn corrupt(column: usize) -> rusqlite::Error {
    rusqlite::Error::InvalidColumnType(column, "say-it prompt".into(), rusqlite::types::Type::Text)
}

fn prompt_of(row: &Row<'_>) -> rusqlite::Result<CachedPrompt> {
    Ok(CachedPrompt {
        id: row.get::<_, i64>(0)? as u64,
        kind: TargetKind::parse(&row.get::<_, String>(1)?).ok_or_else(|| corrupt(1))?,
        key: key_of(row.get(2)?, row.get(3)?).ok_or_else(|| corrupt(2))?,
        target: row.get(4)?,
        source: Source::parse(&row.get::<_, String>(5)?).ok_or_else(|| corrupt(5))?,
        cue: row.get(6)?,
        native_language: row.get(7)?,
        english: row.get(8)?,
        used_wording: row.get(9)?,
        created_at: row.get(10)?,
    })
}

impl PromptStore for SessionPromptStore {
    fn unanswered(&self) -> Result<Vec<CachedPrompt>, SayItError> {
        self.run("read", |connection| {
            let mut statement = connection.prepare(&format!(
                "SELECT {COLUMNS} FROM say_it_prompts WHERE answered_at IS NULL
                 ORDER BY created_at, id"
            ))?;
            let rows = statement.query_map([], prompt_of)?;
            rows.collect()
        })
    }

    fn find_unanswered(&self, id: u64) -> Result<Option<CachedPrompt>, SayItError> {
        self.run("read", |connection| {
            let mut statement = connection.prepare(&format!(
                "SELECT {COLUMNS} FROM say_it_prompts WHERE id = ?1 AND answered_at IS NULL"
            ))?;
            let mut rows = statement.query_map([id as i64], prompt_of)?;
            rows.next().transpose()
        })
    }

    fn made_on(&self, day: &str) -> Result<Vec<TargetKey>, SayItError> {
        self.run("read", |connection| {
            let mut statement = connection.prepare(
                "SELECT card_id, rule_key FROM say_it_prompts
                 WHERE date(created_at / 1000, 'unixepoch', 'localtime') = ?1",
            )?;
            let rows = statement.query_map([day], |row| Ok((row.get(0)?, row.get(1)?)))?;
            let pairs = rows.collect::<rusqlite::Result<Vec<(Option<i64>, Option<String>)>>>()?;
            Ok(pairs
                .into_iter()
                .filter_map(|(card_id, rule_key)| key_of(card_id, rule_key))
                .collect())
        })
    }

    fn add(&self, prompts: &[NewPrompt]) -> Result<(), SayItError> {
        self.run("save", |connection| {
            let transaction = connection.transaction()?;
            for prompt in prompts {
                let (card_id, rule_key) = match &prompt.key {
                    TargetKey::Phrase(id) => (Some(*id as i64), None),
                    TargetKey::Rule(key) => (None, Some(key.as_str())),
                };
                transaction.execute(
                    "INSERT INTO say_it_prompts (target_kind, card_id, rule_key, target, source,
                         cue, native_language, english, used_wording, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                    params![
                        prompt.kind.as_str(),
                        card_id,
                        rule_key,
                        prompt.target,
                        prompt.source.as_str(),
                        prompt.cue,
                        prompt.native_language,
                        prompt.english,
                        prompt.used_wording,
                        prompt.created_at,
                    ],
                )?;
            }
            transaction.commit()
        })
    }

    fn remove(&self, ids: &[u64]) -> Result<(), SayItError> {
        self.run("clear", |connection| {
            let transaction = connection.transaction()?;
            for id in ids {
                transaction.execute("DELETE FROM say_it_prompts WHERE id = ?1", [*id as i64])?;
            }
            transaction.commit()
        })
    }

    fn mark_answered(
        &self,
        id: u64,
        passed: bool,
        input: InputKind,
        now_ms: i64,
    ) -> Result<(), SayItError> {
        self.run("save", |connection| {
            connection
                .execute(
                    "UPDATE say_it_prompts SET answered_at = ?2, passed = ?3, input = ?4
                     WHERE id = ?1 AND answered_at IS NULL",
                    params![id as i64, now_ms, passed, input.as_str()],
                )
                .map(|_| ())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::test_memory::TestMemory;

    fn new_prompt(key: TargetKey, kind: TargetKind, at: i64) -> NewPrompt {
        NewPrompt {
            key,
            kind,
            source: Source::Due,
            target: "however".into(),
            cue: "Я устал, однако работаю.".into(),
            native_language: "ru".into(),
            english: "I am tired; however, I work.".into(),
            used_wording: "however".into(),
            created_at: at,
        }
    }

    fn store() -> (TestMemory, SessionPromptStore) {
        let memory = TestMemory::open();
        let store = SessionPromptStore::new(memory.sessions.clone());
        (memory, store)
    }

    #[test]
    fn a_rule_prompt_round_trips_oldest_first() {
        let (_memory, store) = store();
        store
            .add(&[
                new_prompt(TargetKey::Rule("articles".into()), TargetKind::Rule, 2_000),
                new_prompt(
                    TargetKey::Rule("prepositions".into()),
                    TargetKind::Rule,
                    1_000,
                ),
            ])
            .unwrap();
        let waiting = store.unanswered().unwrap();
        assert_eq!(waiting.len(), 2);
        assert_eq!(waiting[0].key, TargetKey::Rule("prepositions".into()));
        assert_eq!(waiting[0].kind, TargetKind::Rule);
        assert_eq!(waiting[0].cue, "Я устал, однако работаю.");
    }

    #[test]
    fn answering_hides_the_prompt_and_stores_only_the_outcome() {
        let (memory, store) = store();
        store
            .add(&[new_prompt(
                TargetKey::Rule("articles".into()),
                TargetKind::Rule,
                1_000,
            )])
            .unwrap();
        let id = store.unanswered().unwrap()[0].id;
        store
            .mark_answered(id, true, InputKind::Typed, 5_000)
            .unwrap();
        assert!(store.unanswered().unwrap().is_empty());
        assert!(store.find_unanswered(id).unwrap().is_none());
        let row: (i64, i64, String) = memory
            .sessions
            .with_connection(|connection| {
                connection.query_row(
                    "SELECT answered_at, passed, input FROM say_it_prompts WHERE id = ?1",
                    [id as i64],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
            })
            .unwrap();
        assert_eq!(row, (5_000, 1, "typed".to_string()));
    }

    #[test]
    fn remove_deletes_prompts_and_made_on_counts_the_local_day() {
        let (memory, store) = store();
        let day: String = memory
            .sessions
            .with_connection(|connection| {
                connection.query_row("SELECT date('now', 'localtime')", [], |row| row.get(0))
            })
            .unwrap();
        let now = crate::learning::now_ms();
        let key = TargetKey::Rule("articles".into());
        store
            .add(&[
                new_prompt(key.clone(), TargetKind::Rule, now),
                new_prompt(key.clone(), TargetKind::Rule, 1_000),
            ])
            .unwrap();
        assert_eq!(store.made_on(&day).unwrap(), vec![key]);
        let ids: Vec<u64> = store.unanswered().unwrap().iter().map(|p| p.id).collect();
        store.remove(&ids).unwrap();
        assert!(store.unanswered().unwrap().is_empty());
    }

    #[test]
    fn deleting_a_phrase_card_removes_its_prompts() {
        let (memory, store) = store();
        let card = memory
            .learning
            .save_phrase(
                "however",
                "but, in contrast",
                None,
                None,
                crate::learning::CardOrigin::CheckIn,
            )
            .unwrap();
        store
            .add(&[new_prompt(
                TargetKey::Phrase(card.id),
                TargetKind::Phrase,
                1_000,
            )])
            .unwrap();
        assert_eq!(
            store.unanswered().unwrap()[0].key,
            TargetKey::Phrase(card.id)
        );
        memory.learning.delete_phrase(card.id).unwrap();
        assert!(store.unanswered().unwrap().is_empty());
    }
}
