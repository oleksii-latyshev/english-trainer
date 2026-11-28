use super::{
    domain::{prompt_for, summarise, RetellResult, RetellRoundInput, ROUND_COUNT},
    error::RetellingError,
    ports::RetellStore,
};
use serde::Serialize;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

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

    pub fn prompt(&self, offset: u32) -> String {
        prompt_for((self.now_ms)(), offset).to_string()
    }

    pub fn finish(
        &self,
        prompt: &str,
        rounds: &[RetellRoundInput],
    ) -> Result<RetellOutcome, RetellingError> {
        if rounds.len() != ROUND_COUNT {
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
    use std::sync::Mutex;

    #[derive(Clone, Default)]
    struct FakeStore {
        saved: Arc<Mutex<Vec<String>>>,
        knows_session: bool,
    }

    impl RetellStore for FakeStore {
        fn save(&self, prompt: &str, _: &[RetellRoundInput]) -> Result<u64, RetellingError> {
            self.saved.lock().unwrap().push(prompt.to_string());
            Ok(7)
        }

        fn add_reviewed_round(&self, _: u64) -> Result<bool, RetellingError> {
            Ok(self.knows_session)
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
    fn fewer_than_three_rounds_are_refused_and_not_saved() {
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
}
