use super::{
    domain::{
        is_valid_round_count, prompt_for, summarise, PromptInputs, RetellPrompt, RetellResult,
        RetellRoundInput, RECENT_ANSWER_DAYS, RETOLD_SKIP_DAYS,
    },
    error::RetellingError,
    ports::RetellStore,
};
use serde::Serialize;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

const DAY_MS: i64 = 86_400_000;

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct RetellOutcome {
    pub session_id: u64,
    pub result: RetellResult,
}

#[derive(Clone)]
pub struct RetellingService {
    store: Arc<dyn RetellStore>,
    now_ms: fn() -> i64,
}

impl RetellingService {
    pub fn new(store: impl RetellStore + 'static) -> Self {
        Self::with_clock(store, now_ms)
    }

    fn with_clock(store: impl RetellStore + 'static, now_ms: fn() -> i64) -> Self {
        Self {
            store: Arc::new(store),
            now_ms,
        }
    }

    pub fn prompt(&self, offset: u32) -> RetellPrompt {
        let now = (self.now_ms)();
        prompt_for(now, offset, &self.inputs(now))
    }

    fn inputs(&self, now: i64) -> PromptInputs {
        PromptInputs {
            answers: self
                .store
                .answered_questions(now - RECENT_ANSWER_DAYS * DAY_MS)
                .unwrap_or_default(),
            profile: self.store.profile().unwrap_or_default(),
            retold: self
                .store
                .retold_prompts(now - RETOLD_SKIP_DAYS * DAY_MS)
                .unwrap_or_default(),
        }
    }

    pub fn finish(
        &self,
        prompt: &str,
        rounds: &[RetellRoundInput],
    ) -> Result<RetellOutcome, RetellingError> {
        if !is_valid_round_count(rounds.len()) {
            return Err(RetellingError::WrongRoundCount);
        }
        let session_id = self.store.save(prompt, rounds)?;
        Ok(RetellOutcome {
            session_id,
            result: summarise(rounds),
        })
    }

    pub fn review_last_round(&self, session_id: u64) -> Result<(), RetellingError> {
        if self.store.add_reviewed_round(session_id)? {
            Ok(())
        } else {
            Err(RetellingError::UnknownRetelling)
        }
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::retelling::domain::{AnsweredQuestion, RetellProfile, RetellPromptSource};
    use std::sync::Mutex;

    #[derive(Clone, Default)]
    struct FakeStore {
        saved: Arc<Mutex<Vec<String>>>,
        knows_session: bool,
        answers: Vec<AnsweredQuestion>,
        profile: RetellProfile,
        retold: Vec<String>,
        retold_since: Arc<Mutex<Vec<i64>>>,
    }

    impl RetellStore for FakeStore {
        fn save(&self, prompt: &str, _: &[RetellRoundInput]) -> Result<u64, RetellingError> {
            self.saved.lock().unwrap().push(prompt.to_string());
            Ok(7)
        }

        fn add_reviewed_round(&self, _: u64) -> Result<bool, RetellingError> {
            Ok(self.knows_session)
        }

        fn answered_questions(&self, _: i64) -> Result<Vec<AnsweredQuestion>, RetellingError> {
            Ok(self.answers.clone())
        }

        fn profile(&self) -> Result<RetellProfile, RetellingError> {
            Ok(self.profile.clone())
        }

        fn retold_prompts(&self, since_ms: i64) -> Result<Vec<String>, RetellingError> {
            self.retold_since.lock().unwrap().push(since_ms);
            Ok(self.retold.clone())
        }
    }

    fn round() -> RetellRoundInput {
        RetellRoundInput {
            transcript: "a memory leak in the parser".into(),
            duration_ms: 60_000,
            long_pauses: 1,
        }
    }

    fn service(store: FakeStore) -> RetellingService {
        RetellingService::with_clock(store, || 0)
    }

    #[test]
    fn three_rounds_are_saved_and_summarised() {
        let store = FakeStore::default();
        let saved = store.saved.clone();
        let outcome = service(store)
            .finish("Tell me", &[round(), round(), round()])
            .unwrap();
        assert_eq!(outcome.session_id, 7);
        assert_eq!(outcome.result.metrics.len(), 4);
        assert_eq!(*saved.lock().unwrap(), ["Tell me"]);
    }

    #[test]
    fn one_round_is_saved_for_a_lesson_retell() {
        let outcome = service(FakeStore::default())
            .finish("Tell me", &[round()])
            .unwrap();
        assert_eq!(outcome.result.metrics.len(), 3);
    }

    #[test]
    fn two_rounds_are_refused_and_not_saved_and_not_saved() {
        let store = FakeStore::default();
        let saved = store.saved.clone();
        let result = service(store).finish("Tell me", &[round(), round()]);
        assert!(matches!(result, Err(RetellingError::WrongRoundCount)));
        assert!(saved.lock().unwrap().is_empty());
    }

    #[test]
    fn reviewing_an_unknown_retelling_is_an_error() {
        let result = service(FakeStore::default()).review_last_round(3);
        assert!(matches!(result, Err(RetellingError::UnknownRetelling)));
        let known = FakeStore {
            knows_session: true,
            ..FakeStore::default()
        };
        assert!(service(known).review_last_round(3).is_ok());
    }

    #[test]
    fn the_prompt_comes_from_a_recent_short_answer() {
        let store = FakeStore {
            answers: vec![AnsweredQuestion {
                answered_at: 1_000,
                question: "Where would you like to travel next?".into(),
                answer: "Japan.".into(),
            }],
            ..FakeStore::default()
        };
        let prompt = service(store).prompt(0);
        assert!(prompt.text.contains("travel next"));
        assert_eq!(
            prompt.source,
            RetellPromptSource::Conversation { answered_at: 1_000 }
        );
    }

    #[test]
    fn a_prompt_retold_in_the_last_week_is_looked_up_from_seven_days_back() {
        let store = FakeStore::default();
        let since = store.retold_since.clone();
        let _ = RetellingService::with_clock(store, || 10 * DAY_MS).prompt(0);
        assert_eq!(*since.lock().unwrap(), [3 * DAY_MS]);
    }
}
