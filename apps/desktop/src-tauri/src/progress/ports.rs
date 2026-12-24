use super::{domain::ProgressData, error::ProgressError};

pub trait ProgressStore: Send + Sync {
    fn read(&self, now_ms: i64) -> Result<ProgressData, ProgressError>;
    fn save_pace_target(&self, words_per_minute: u32) -> Result<(), ProgressError>;
}
