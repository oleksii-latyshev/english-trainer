use crate::conversation::SessionStore;
use crate::lesson::{
    domain::{Lesson, LessonLength, StepStatus},
    error::LessonError,
    ports::LessonStore,
};
use rusqlite::{params, Connection, OptionalExtension};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct SessionLessonStore {
    sessions: SessionStore,
}

impl SessionLessonStore {
    pub fn new(sessions: SessionStore) -> Self {
        Self { sessions }
    }
}

fn storage(operation: &'static str) -> impl FnOnce(rusqlite::Error) -> LessonError {
    move |source| LessonError::Storage {
        operation,
        source: Box::new(source),
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}

fn status(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<StepStatus> {
    StepStatus::parse(&row.get::<_, String>(index)?).ok_or(rusqlite::Error::InvalidQuery)
}

fn length(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<LessonLength> {
    LessonLength::parse(&row.get::<_, String>(index)?).ok_or(rusqlite::Error::InvalidQuery)
}

fn id(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<Option<u64>> {
    row.get::<_, Option<i64>>(index)?
        .map(|value| u64::try_from(value).map_err(|_| rusqlite::Error::InvalidQuery))
        .transpose()
}

fn sql_id(value: Option<u64>) -> rusqlite::Result<Option<i64>> {
    value
        .map(|id| i64::try_from(id).map_err(|_| rusqlite::Error::InvalidQuery))
        .transpose()
}

fn load(connection: &Connection, day: &str) -> rusqlite::Result<Option<Lesson>> {
    connection
        .query_row(
            "SELECT day, fix_yesterday, phrases, talk, debrief, lock_in, retell, session_id, retell_session_id, retell_words_per_minute, length, listen, write
             FROM lessons WHERE day = ?1",
            [day],
            |row| {
                Ok(Lesson {
                    day: row.get(0)?,
                    fix_yesterday: status(row, 1)?,
                    phrases: status(row, 2)?,
                    talk: status(row, 3)?,
                    debrief: status(row, 4)?,
                    lock_in: status(row, 5)?,
                    retell: status(row, 6)?,
                    session_id: id(row, 7)?,
                    retell_session_id: id(row, 8)?,
                    retell_words_per_minute: row
                        .get::<_, Option<i64>>(9)?
                        .map(|value| u32::try_from(value).unwrap_or(0)),
                    length: length(row, 10)?,
                    listen: status(row, 11)?,
                    write: status(row, 12)?,
                })
            },
        )
        .optional()
}

fn save(connection: &Connection, lesson: &Lesson) -> rusqlite::Result<()> {
    let now = now_ms();
    connection.execute(
        "INSERT INTO lessons (day, fix_yesterday, phrases, talk, debrief, lock_in, retell, session_id, retell_session_id, retell_words_per_minute, length, listen, write, started_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?14)
         ON CONFLICT(day) DO UPDATE SET
            fix_yesterday = excluded.fix_yesterday, phrases = excluded.phrases, talk = excluded.talk, debrief = excluded.debrief,
            lock_in = excluded.lock_in, retell = excluded.retell, session_id = excluded.session_id,
            retell_session_id = excluded.retell_session_id,
            retell_words_per_minute = excluded.retell_words_per_minute,
            length = excluded.length, listen = excluded.listen, write = excluded.write,
            updated_at = excluded.updated_at",
        params![
            lesson.day,
            lesson.fix_yesterday.as_str(),
            lesson.phrases.as_str(),
            lesson.talk.as_str(),
            lesson.debrief.as_str(),
            lesson.lock_in.as_str(),
            lesson.retell.as_str(),
            sql_id(lesson.session_id)?,
            sql_id(lesson.retell_session_id)?,
            lesson.retell_words_per_minute.map(i64::from),
            lesson.length.as_str(),
            lesson.listen.as_str(),
            lesson.write.as_str(),
            now,
        ],
    )?;
    Ok(())
}

fn today(connection: &Connection) -> rusqlite::Result<String> {
    connection.query_row("SELECT date('now', 'localtime')", [], |row| row.get(0))
}

impl LessonStore for SessionLessonStore {
    fn today(&self) -> Result<String, LessonError> {
        self.sessions
            .with_connection(|connection| today(connection))
            .map_err(storage("read"))
    }

    fn load(&self, day: &str) -> Result<Option<Lesson>, LessonError> {
        self.sessions
            .with_connection(|connection| load(connection, day))
            .map_err(storage("read"))
    }

    fn save(&self, lesson: &Lesson) -> Result<(), LessonError> {
        self.sessions
            .with_connection(|connection| save(connection, lesson))
            .map_err(storage("save"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::domain::{LessonStep, StepEvidence};
    use crate::persistence::SessionDatabase;

    #[test]
    fn a_saved_lesson_is_read_back_with_its_steps_and_evidence() {
        let db = SessionDatabase::open_in_memory().unwrap();
        let mut lesson = Lesson::new("2026-12-09".into(), true, false, LessonLength::Long);
        lesson.skip(LessonStep::FixYesterday).unwrap();
        lesson.skip(LessonStep::Listen).unwrap();
        lesson
            .complete(
                LessonStep::Talk,
                StepEvidence {
                    session_id: Some(12),
                    words_per_minute: None,
                },
            )
            .unwrap();
        save(db.connection(), &lesson).unwrap();
        assert_eq!(load(db.connection(), "2026-12-09").unwrap(), Some(lesson));
    }

    #[test]
    fn saving_again_updates_the_same_day() {
        let db = SessionDatabase::open_in_memory().unwrap();
        let mut lesson = Lesson::new("2026-12-09".into(), false, false, LessonLength::Standard);
        save(db.connection(), &lesson).unwrap();
        lesson.skip(LessonStep::Talk).unwrap();
        save(db.connection(), &lesson).unwrap();
        let rows: i64 = db
            .connection()
            .query_row("SELECT COUNT(*) FROM lessons", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 1);
        assert_eq!(
            load(db.connection(), "2026-12-09")
                .unwrap()
                .map(|l| l.debrief),
            Some(StepStatus::NotNeeded)
        );
    }

    #[test]
    fn another_day_has_no_lesson() {
        let db = SessionDatabase::open_in_memory().unwrap();
        save(
            db.connection(),
            &Lesson::new("2026-12-09".into(), true, false, LessonLength::Standard),
        )
        .unwrap();
        assert_eq!(load(db.connection(), "2026-12-10").unwrap(), None);
    }

    #[test]
    fn today_is_a_local_calendar_day() {
        let db = SessionDatabase::open_in_memory().unwrap();
        let day = today(db.connection()).unwrap();
        assert_eq!(day.len(), 10);
        assert_eq!(day.matches('-').count(), 2);
    }
}
