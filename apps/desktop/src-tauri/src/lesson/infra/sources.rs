use crate::conversation::SessionStore;
use crate::daily_phrases::DailyPhrasesService;
use crate::lesson::{
    domain::{LessonPace, LessonPhrase, TomorrowFix},
    error::LessonError,
    ports::{LessonSources, PaceReading},
};
use crate::mistakes::{FixYesterdayService, HeardFix, LockInService};
use crate::progress::ProgressService;
use crate::retelling::{domain::conversation_prompt_text, RetellingService};
use rusqlite::{Connection, OptionalExtension};

const FIRST_FALLBACK_OFFSET: u32 = 0;

pub struct ContextSources {
    sessions: SessionStore,
    progress: ProgressService,
    retelling: RetellingService,
    fix_yesterday: FixYesterdayService,
    lock_in: LockInService,
    daily_phrases: DailyPhrasesService,
}

impl ContextSources {
    pub fn new(
        sessions: SessionStore,
        progress: ProgressService,
        retelling: RetellingService,
        fix_yesterday: FixYesterdayService,
        lock_in: LockInService,
        daily_phrases: DailyPhrasesService,
    ) -> Self {
        Self {
            sessions,
            progress,
            retelling,
            fix_yesterday,
            lock_in,
            daily_phrases,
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

fn retell_transcript(connection: &Connection, session_id: u64) -> rusqlite::Result<String> {
    let Ok(sql_id) = i64::try_from(session_id) else {
        return Ok(String::new());
    };
    let mut statement = connection
        .prepare("SELECT transcript FROM retell_rounds WHERE session_id = ?1 ORDER BY round")?;
    let rounds: Vec<String> = statement
        .query_map([sql_id], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    Ok(rounds.join(" "))
}

fn conversation_answers(connection: &Connection, session_id: u64) -> rusqlite::Result<Vec<String>> {
    let Ok(sql_id) = i64::try_from(session_id) else {
        return Ok(Vec::new());
    };
    let mut statement = connection
        .prepare("SELECT user_transcript FROM turns WHERE session_id = ?1 ORDER BY sequence")?;
    let answers = statement.query_map([sql_id], |row| row.get(0))?;
    answers.collect()
}

fn source_error(error: impl std::fmt::Display) -> LessonError {
    LessonError::Source(error.to_string())
}

impl LessonSources for ContextSources {
    fn has_fix_items(&self) -> Result<bool, LessonError> {
        self.fix_yesterday
            .start()
            .map(|view| !view.cards.is_empty())
            .map_err(|error| LessonError::Source(error.to_string()))
    }

    fn has_phrases(&self) -> Result<bool, LessonError> {
        self.daily_phrases
            .start()
            .map(|view| !view.entries.is_empty() || !view.earlier.is_empty())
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

    fn conversation_pace(&self, session_id: u64) -> Result<Option<u32>, LessonError> {
        let trend = self.progress.progress().map_err(source_error)?.pace;
        Ok(trend
            .conversations
            .iter()
            .find(|pace| pace.session_id == session_id)
            .map(|pace| pace.words_per_minute))
    }

    fn heard_again(
        &self,
        session_id: u64,
        retell_session_id: u64,
    ) -> Result<Vec<HeardFix>, LessonError> {
        let transcript = self
            .sessions
            .with_connection(|connection| retell_transcript(connection, retell_session_id))
            .map_err(source_failure("read"))?;
        self.lock_in
            .heard_again(session_id, &transcript)
            .map_err(source_error)
    }

    fn phrases(
        &self,
        session_id: u64,
        retell_session_id: Option<u64>,
    ) -> Result<Vec<LessonPhrase>, LessonError> {
        let (answers, retelling) = self
            .sessions
            .with_connection(|connection| {
                Ok((
                    conversation_answers(connection, session_id)?,
                    retell_session_id
                        .map(|id| retell_transcript(connection, id))
                        .transpose()?,
                ))
            })
            .map_err(source_failure("read"))?;
        let in_conversation = self.daily_phrases.used_in(&answers).map_err(source_error)?;
        let in_say_again = self
            .daily_phrases
            .used_in(&retelling.into_iter().collect::<Vec<_>>())
            .map_err(source_error)?;
        Ok(in_conversation
            .into_iter()
            .zip(in_say_again)
            .map(|(before, after)| LessonPhrase {
                phrase: before.phrase,
                meaning: before.meaning,
                in_conversation: before.sentence,
                in_say_again: after.sentence,
            })
            .collect())
    }

    fn came_back(&self, mistake_ids: &[u64]) -> Result<(), LessonError> {
        self.fix_yesterday
            .came_back(mistake_ids)
            .map_err(source_error)
    }

    fn tomorrow(&self) -> Result<Vec<TomorrowFix>, LessonError> {
        let items = self.fix_yesterday.tomorrow().map_err(source_error)?;
        Ok(items
            .into_iter()
            .map(|item| TomorrowFix {
                mistake_id: item.mistake_id,
                said: item.said,
                corrected: item.corrected,
                came_back: false,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::{retelling::SavedRound, SessionDatabase};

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
    fn the_retelling_is_every_round_in_order() {
        let mut db = SessionDatabase::open_in_memory().unwrap();
        let round = |transcript: &str| SavedRound {
            transcript: transcript.into(),
            duration_ms: 1_000,
            long_pauses: 0,
        };
        let id = db
            .save_retelling("Tell me.", &[round("First round."), round("Second round.")])
            .unwrap();
        assert_eq!(
            retell_transcript(db.connection(), id).unwrap(),
            "First round. Second round."
        );
    }

    #[test]
    fn the_answers_are_the_learner_s_turns_in_order() {
        let mut db = SessionDatabase::open_in_memory().unwrap();
        let id = db.create_session("Where?").unwrap();
        db.connection()
            .execute_batch(&format!(
                "INSERT INTO turns (session_id, sequence, user_transcript, assistant_reply, assistant_question, created_at)
                 VALUES ({id}, 2, 'Second.', '', '', 0), ({id}, 1, 'First.', '', '', 0);"
            ))
            .unwrap();
        assert_eq!(
            conversation_answers(db.connection(), id).unwrap(),
            ["First.", "Second."]
        );
    }

    #[test]
    fn an_unknown_conversation_has_no_topic() {
        let db = SessionDatabase::open_in_memory().unwrap();
        assert_eq!(opening_question(db.connection(), 99).unwrap(), None);
    }
}
