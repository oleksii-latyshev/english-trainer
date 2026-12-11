use crate::conversation::SessionStore;
use crate::lesson::{
    domain::LessonPace,
    error::LessonError,
    ports::{LessonSources, PaceReading},
};
use crate::mistakes::FixYesterdayService;
use crate::progress::ProgressService;
use crate::retelling::{domain::conversation_prompt_text, RetellingService};
use rusqlite::{Connection, OptionalExtension};

const FIRST_FALLBACK_OFFSET: u32 = 0;

pub struct ContextSources {
    sessions: SessionStore,
    progress: ProgressService,
    retelling: RetellingService,
    fix_yesterday: FixYesterdayService,
}

impl ContextSources {
    pub fn new(
        sessions: SessionStore,
        progress: ProgressService,
        retelling: RetellingService,
        fix_yesterday: FixYesterdayService,
    ) -> Self {
        Self {
            sessions,
            progress,
            retelling,
            fix_yesterday,
        }
    }
}

fn source_failure(operation: &'static str) -> impl FnOnce(rusqlite::Error) -> LessonError {
    move |source| LessonError::Storage {
        operation,
        source: Box::new(source),
    }
}

fn opening_question(connection: &Connection, session_id: u64) -> rusqlite::Result<Option<String>> {
    let Ok(sql_id) = i64::try_from(session_id) else {
        return Ok(None);
    };
    connection
        .query_row(
            "SELECT opening_question FROM sessions WHERE id = ?1",
            [sql_id],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map(|question| question.filter(|text| !text.trim().is_empty()))
}

impl LessonSources for ContextSources {
    fn has_fix_items(&self) -> Result<bool, LessonError> {
        self.fix_yesterday
            .start()
            .map(|view| !view.cards.is_empty())
            .map_err(|error| LessonError::Source(error.to_string()))
    }

    fn pace(&self) -> Result<PaceReading, LessonError> {
        let trend = self
            .progress
            .progress()
            .map_err(|error| LessonError::Source(error.to_string()))?
            .pace;
        Ok(PaceReading {
            pace: trend.recent.map(|recent| LessonPace {
                recent,
                target: trend.target,
            }),
            is_below_target: trend.is_below_target,
        })
    }

    fn conversation_prompt(&self, session_id: u64) -> Result<Option<String>, LessonError> {
        self.sessions
            .with_connection(|connection| opening_question(connection, session_id))
            .map(|question| question.map(|text| conversation_prompt_text(&text)))
            .map_err(source_failure("read"))
    }

    fn fallback_prompt(&self) -> String {
        self.retelling.prompt(FIRST_FALLBACK_OFFSET).text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::SessionDatabase;

    #[test]
    fn the_topic_is_the_opening_question_of_the_conversation() {
        let mut db = SessionDatabase::open_in_memory().unwrap();
        let id = db.create_session("What did you do last weekend?").unwrap();
        assert_eq!(
            opening_question(db.connection(), id).unwrap().as_deref(),
            Some("What did you do last weekend?")
        );
    }

    #[test]
    fn an_unknown_conversation_has_no_topic() {
        let db = SessionDatabase::open_in_memory().unwrap();
        assert_eq!(opening_question(db.connection(), 99).unwrap(), None);
    }
}
