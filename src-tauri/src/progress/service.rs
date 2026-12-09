use super::{
    domain::{is_valid_target, summarise, Progress},
    error::ProgressError,
    ports::ProgressStore,
};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone)]
pub struct ProgressService {
    store: Arc<dyn ProgressStore>,
    now_ms: fn() -> i64,
}

impl ProgressService {
    pub fn new(store: impl ProgressStore + 'static) -> Self {
        Self::with_clock(store, now_ms)
    }

    fn with_clock(store: impl ProgressStore + 'static, now_ms: fn() -> i64) -> Self {
        Self {
            store: Arc::new(store),
            now_ms,
        }
    }

    pub fn progress(&self) -> Result<Progress, ProgressError> {
        Ok(summarise(&self.store.read((self.now_ms)())?))
    }

    pub fn set_pace_target(&self, words_per_minute: u32) -> Result<(), ProgressError> {
        if !is_valid_target(words_per_minute) {
            return Err(ProgressError::PaceTargetOutOfRange { words_per_minute });
        }
        self.store.save_pace_target(words_per_minute)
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
    use crate::progress::domain::{ProgressData, WEEKS};

    #[derive(Default)]
    struct FakeStore {
        failing: bool,
        saved: Arc<std::sync::Mutex<Vec<u32>>>,
    }

    impl ProgressStore for FakeStore {
        fn read(&self, now_ms: i64) -> Result<ProgressData, ProgressError> {
            if self.failing {
                return Err(ProgressError::Storage {
                    operation: "read",
                    source: Box::new(std::io::Error::other("disk")),
                });
            }
            Ok(ProgressData {
                week_starts: (0..WEEKS).map(|week| format!("{now_ms}-{week}")).collect(),
                ..ProgressData::default()
            })
        }

        fn save_pace_target(&self, words_per_minute: u32) -> Result<(), ProgressError> {
            if let Ok(mut saved) = self.saved.lock() {
                saved.push(words_per_minute);
            }
            Ok(())
        }
    }

    #[test]
    fn the_store_is_read_at_the_clock_time() {
        let service = ProgressService::with_clock(FakeStore::default(), || 42);

        let progress = service.progress().unwrap();

        assert_eq!(progress.week_starts[0], "42-0");
        assert_eq!(progress.speaking.minutes, vec![None; WEEKS]);
    }

    #[test]
    fn a_failing_store_is_reported_as_a_storage_error() {
        let service = ProgressService::with_clock(
            FakeStore {
                failing: true,
                ..FakeStore::default()
            },
            || 42,
        );

        assert!(matches!(
            service.progress(),
            Err(ProgressError::Storage { .. })
        ));
    }

    #[test]
    fn a_pace_target_in_range_is_saved_and_one_outside_is_refused() {
        let store = FakeStore::default();
        let saved = store.saved.clone();
        let service = ProgressService::with_clock(store, || 42);

        service.set_pace_target(140).unwrap();
        let refused = service.set_pace_target(400);

        assert!(matches!(
            refused,
            Err(ProgressError::PaceTargetOutOfRange {
                words_per_minute: 400
            })
        ));
        assert_eq!(*saved.lock().unwrap(), vec![140]);
    }
}
