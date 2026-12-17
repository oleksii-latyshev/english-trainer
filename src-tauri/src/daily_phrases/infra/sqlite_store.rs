use crate::conversation::SessionStore;
use crate::daily_phrases::domain::build_prompt::BuildPrompt;
use crate::daily_phrases::domain::material::PhraseMaterial;
use crate::daily_phrases::domain::progress::{PhraseEntry, StageResult, UseResult};
use crate::daily_phrases::error::DailyPhrasesError;
use crate::daily_phrases::ports::PhraseStore;
use crate::learning::normalize_phrase;
use crate::mistakes::domain::practice::InputKind;
use rusqlite::{named_params, params, Connection};
use std::collections::HashSet;

#[derive(Clone)]
pub struct SessionPhraseStore {
    sessions: SessionStore,
}

impl SessionPhraseStore {
    pub fn new(sessions: SessionStore) -> Self {
        Self { sessions }
    }

    fn run<T>(
        &self,
        operation: &'static str,
        work: impl FnOnce(&mut Connection) -> rusqlite::Result<T>,
    ) -> Result<T, DailyPhrasesError> {
        self.sessions
            .with_connection(work)
            .map_err(DailyPhrasesError::storage(operation))
    }
}

const COLUMNS: &str = "position, item_json, card_id, met_at,
    build_passed, build_answer, build_input, build_at,
    fill_passed, fill_answer, fill_input, fill_at,
    use_answer, use_used, use_tries, use_input, use_at,
    build_prompt, build_prompt_language";

fn corrupt(error: serde_json::Error) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(1, rusqlite::types::Type::Text, Box::new(error))
}

fn input_of(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<Option<InputKind>> {
    Ok(row
        .get::<_, Option<String>>(index)?
        .and_then(|text| InputKind::parse(&text)))
}

fn stage_of(
    row: &rusqlite::Row<'_>,
    passed: usize,
    answer: usize,
    input: usize,
    at: usize,
) -> rusqlite::Result<Option<StageResult>> {
    if row.get::<_, Option<i64>>(at)?.is_none() {
        return Ok(None);
    }
    Ok(Some(StageResult {
        passed: row.get::<_, Option<i64>>(passed)? == Some(1),
        answer: row.get(answer)?,
        input: input_of(row, input)?,
    }))
}

fn entry_of(row: &rusqlite::Row<'_>) -> rusqlite::Result<PhraseEntry> {
    let material: PhraseMaterial =
        serde_json::from_str(&row.get::<_, String>(1)?).map_err(corrupt)?;
    let build_prompt = match row.get::<_, Option<String>>(17)? {
        Some(text) => BuildPrompt {
            text,
            native_language: row.get(18)?,
        },
        None => BuildPrompt::meaning_of(&material),
    };
    Ok(PhraseEntry {
        position: u32::try_from(row.get::<_, i64>(0)?).unwrap_or(0),
        build_prompt,
        material,
        card_id: row
            .get::<_, Option<i64>>(2)?
            .and_then(|id| u64::try_from(id).ok()),
        met: row.get::<_, Option<i64>>(3)?.is_some(),
        build: stage_of(row, 4, 5, 6, 7)?,
        fill: stage_of(row, 8, 9, 10, 11)?,
        use_result: UseResult {
            answer: row.get(12)?,
            used: row.get::<_, i64>(13)? == 1,
            tries: u32::try_from(row.get::<_, i64>(14)?).unwrap_or(0),
            input: input_of(row, 15)?,
            done: row.get::<_, Option<i64>>(16)?.is_some(),
        },
    })
}

fn read_entries(connection: &Connection, day: &str) -> rusqlite::Result<Vec<PhraseEntry>> {
    let mut statement = connection.prepare(&format!(
        "SELECT {COLUMNS} FROM daily_phrase_items WHERE day = ?1 ORDER BY position"
    ))?;
    let rows = statement.query_map([day], entry_of)?;
    rows.collect()
}

fn create_entries(
    connection: &mut Connection,
    day: &str,
    entries: &[PhraseEntry],
    now_ms: i64,
) -> rusqlite::Result<Vec<PhraseEntry>> {
    let transaction = connection.transaction()?;
    for entry in entries {
        let item = serde_json::to_string(&entry.material)
            .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
        transaction.execute(
            "INSERT OR IGNORE INTO daily_phrase_items
                (day, position, phrase, normalized_phrase, source, item_json, card_id, created_at,
                 build_prompt, build_prompt_language)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                day,
                i64::from(entry.position),
                entry.material.phrase,
                normalize_phrase(&entry.material.phrase),
                serde_json::to_value(entry.material.source)
                    .ok()
                    .and_then(|value| value.as_str().map(str::to_string))
                    .unwrap_or_default(),
                item,
                entry.card_id.and_then(|id| i64::try_from(id).ok()),
                now_ms,
                entry.build_prompt.text,
                entry.build_prompt.native_language
            ],
        )?;
    }
    let stored = read_entries(&transaction, day)?;
    transaction.commit()?;
    Ok(stored)
}

fn save_entry(
    connection: &Connection,
    day: &str,
    entry: &PhraseEntry,
    now_ms: i64,
) -> rusqlite::Result<()> {
    let build = entry.build.as_ref();
    let fill = entry.fill.as_ref();
    let used = &entry.use_result;
    connection.execute(
        "UPDATE daily_phrase_items SET
            met_at = CASE WHEN :met THEN COALESCE(met_at, :now) END,
            build_passed = :build_passed, build_answer = :build_answer, build_input = :build_input,
            build_at = CASE WHEN :build_done THEN COALESCE(build_at, :now) END,
            fill_passed = :fill_passed, fill_answer = :fill_answer, fill_input = :fill_input,
            fill_at = CASE WHEN :fill_done THEN COALESCE(fill_at, :now) END,
            use_answer = :use_answer, use_used = :use_used, use_tries = :use_tries,
            use_input = :use_input,
            use_at = CASE WHEN :use_done THEN COALESCE(use_at, :now) END
         WHERE day = :day AND position = :position",
        named_params! {
            ":day": day,
            ":position": i64::from(entry.position),
            ":now": now_ms,
            ":met": entry.met,
            ":build_passed": build.map(|result| result.passed),
            ":build_answer": build.and_then(|result| result.answer.clone()),
            ":build_input": build.and_then(|result| result.input).map(InputKind::as_str),
            ":build_done": build.is_some(),
            ":fill_passed": fill.map(|result| result.passed),
            ":fill_answer": fill.and_then(|result| result.answer.clone()),
            ":fill_input": fill.and_then(|result| result.input).map(InputKind::as_str),
            ":fill_done": fill.is_some(),
            ":use_answer": used.answer,
            ":use_used": used.used,
            ":use_tries": i64::from(used.tries),
            ":use_input": used.input.map(InputKind::as_str),
            ":use_done": used.done,
        },
    )?;
    Ok(())
}

fn save_build_prompt(
    connection: &Connection,
    day: &str,
    position: u32,
    prompt: &BuildPrompt,
) -> rusqlite::Result<()> {
    connection.execute(
        "UPDATE daily_phrase_items SET build_prompt = ?3, build_prompt_language = ?4
         WHERE day = ?1 AND position = ?2",
        params![
            day,
            i64::from(position),
            prompt.text,
            prompt.native_language
        ],
    )?;
    Ok(())
}

fn taught_before(connection: &Connection, day: &str) -> rusqlite::Result<HashSet<String>> {
    let mut statement =
        connection.prepare("SELECT normalized_phrase FROM daily_phrase_items WHERE day < ?1")?;
    let rows = statement.query_map([day], |row| row.get::<_, String>(0))?;
    rows.collect()
}

impl PhraseStore for SessionPhraseStore {
    fn today(&self) -> Result<String, DailyPhrasesError> {
        self.run("read", |connection| {
            connection.query_row("SELECT date('now', 'localtime')", [], |row| row.get(0))
        })
    }

    fn entries(&self, day: &str) -> Result<Vec<PhraseEntry>, DailyPhrasesError> {
        self.run("read", |connection| read_entries(connection, day))
    }

    fn taught_before(&self, day: &str) -> Result<HashSet<String>, DailyPhrasesError> {
        self.run("read", |connection| taught_before(connection, day))
    }

    fn create(
        &self,
        day: &str,
        entries: &[PhraseEntry],
        now_ms: i64,
    ) -> Result<Vec<PhraseEntry>, DailyPhrasesError> {
        self.run("save", |connection| {
            create_entries(connection, day, entries, now_ms)
        })
    }

    fn save_build_prompt(
        &self,
        day: &str,
        position: u32,
        prompt: &BuildPrompt,
    ) -> Result<(), DailyPhrasesError> {
        self.run("save", |connection| {
            save_build_prompt(connection, day, position, prompt)
        })
    }

    fn save_progress(
        &self,
        day: &str,
        entry: &PhraseEntry,
        now_ms: i64,
    ) -> Result<(), DailyPhrasesError> {
        self.run("save", |connection| {
            save_entry(connection, day, entry, now_ms)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::daily_phrases::domain::bank::bank_material;
    use crate::daily_phrases::domain::progress::{apply_answer, PhraseStage};
    use crate::persistence::SessionDatabase;

    fn entries() -> Vec<PhraseEntry> {
        (0..3)
            .map(|index| {
                PhraseEntry::new(
                    u32::try_from(index).unwrap(),
                    bank_material(index).unwrap(),
                    None,
                )
            })
            .collect()
    }

    #[test]
    fn a_created_set_is_read_back_unchanged_and_creating_again_keeps_the_first() {
        let mut db = SessionDatabase::open_in_memory().unwrap();
        let created = create_entries(db.connection_mut(), "2026-12-11", &entries(), 5).unwrap();
        assert_eq!(created, entries());
        let mut other = entries();
        other[0].material.phrase = "changed".into();
        let again = create_entries(db.connection_mut(), "2026-12-11", &other, 6).unwrap();
        assert_eq!(again, entries());
    }

    #[test]
    fn progress_is_saved_for_every_stage_and_read_back() {
        let mut db = SessionDatabase::open_in_memory().unwrap();
        create_entries(db.connection_mut(), "2026-12-11", &entries(), 5).unwrap();
        let mut entry = entries().remove(1);
        apply_answer(&mut entry, PhraseStage::Meet, None, InputKind::Typed);
        apply_answer(
            &mut entry,
            PhraseStage::Build,
            Some("wrong order"),
            InputKind::Typed,
        );
        apply_answer(&mut entry, PhraseStage::Fill, None, InputKind::Typed);
        apply_answer(
            &mut entry,
            PhraseStage::Use,
            Some("Nope."),
            InputKind::Spoken,
        );
        save_entry(db.connection(), "2026-12-11", &entry, 9).unwrap();
        let stored = read_entries(db.connection(), "2026-12-11").unwrap();
        assert_eq!(stored[1], entry);
        assert!(stored[1].met && !stored[1].use_result.done);
        assert!(!stored[0].met);
    }

    #[test]
    fn a_native_build_prompt_is_kept_and_a_day_without_one_reads_the_meaning() {
        let mut db = SessionDatabase::open_in_memory().unwrap();
        let set = entries();
        create_entries(db.connection_mut(), "2026-12-11", &set, 5).unwrap();
        let native = BuildPrompt::native("ru", "Мне нужно разобраться с этим.".into());
        save_build_prompt(db.connection(), "2026-12-11", 1, &native).unwrap();
        db.connection()
            .execute(
                "UPDATE daily_phrase_items SET build_prompt = NULL WHERE position = 2",
                [],
            )
            .unwrap();
        let stored = read_entries(db.connection(), "2026-12-11").unwrap();
        assert_eq!(
            stored[0].build_prompt,
            BuildPrompt::meaning_of(&set[0].material)
        );
        assert_eq!(stored[1].build_prompt, native);
        assert_eq!(
            stored[2].build_prompt,
            BuildPrompt::meaning_of(&set[2].material)
        );
    }

    #[test]
    fn a_finished_stage_keeps_its_first_timestamp() {
        let mut db = SessionDatabase::open_in_memory().unwrap();
        create_entries(db.connection_mut(), "2026-12-11", &entries(), 5).unwrap();
        let mut entry = entries().remove(0);
        entry.met = true;
        save_entry(db.connection(), "2026-12-11", &entry, 9).unwrap();
        save_entry(db.connection(), "2026-12-11", &entry, 20).unwrap();
        let at: i64 = db
            .connection()
            .query_row(
                "SELECT met_at FROM daily_phrase_items WHERE position = 0",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(at, 9);
    }

    #[test]
    fn only_earlier_days_count_as_taught() {
        let mut db = SessionDatabase::open_in_memory().unwrap();
        create_entries(db.connection_mut(), "2026-12-10", &entries(), 5).unwrap();
        create_entries(db.connection_mut(), "2026-12-11", &entries()[..1], 6).unwrap();
        assert_eq!(
            taught_before(db.connection(), "2026-12-11").unwrap().len(),
            3
        );
        assert!(taught_before(db.connection(), "2026-12-10")
            .unwrap()
            .is_empty());
    }

    #[test]
    fn a_deleted_memory_card_leaves_the_phrase_in_the_set() {
        let mut db = SessionDatabase::open_in_memory().unwrap();
        db.connection()
            .execute(
                "INSERT INTO phrase_cards (id, phrase, normalized_phrase, meaning_or_note, created_at, next_review_at)
                 VALUES (7, 'keep track of', 'keep track of', 'm', 1, 1)",
                [],
            )
            .unwrap();
        let mut set = entries();
        set[0].card_id = Some(7);
        create_entries(db.connection_mut(), "2026-12-11", &set, 5).unwrap();
        db.connection()
            .execute("DELETE FROM phrase_cards WHERE id = 7", [])
            .unwrap();
        let stored = read_entries(db.connection(), "2026-12-11").unwrap();
        assert_eq!(stored.len(), 3);
        assert_eq!(stored[0].card_id, None);
    }
}
