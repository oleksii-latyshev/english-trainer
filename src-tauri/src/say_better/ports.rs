use super::domain::schedule::Review;
use super::domain::selection::Candidate;
use super::error::SayBetterError;

pub trait ReviewStore: Send + Sync {
    /// Answers with a better version from sessions that started before `before_ms`, still in the
    /// queue.
    fn candidates(&self, before_ms: i64) -> Result<Vec<Candidate>, SayBetterError>;
    fn candidate(
        &self,
        session_id: u64,
        sequence: usize,
        before_ms: i64,
    ) -> Result<Option<Candidate>, SayBetterError>;
    fn save(&self, session_id: u64, sequence: usize, review: &Review)
        -> Result<(), SayBetterError>;
    fn utc_offset_ms(&self, at_ms: i64) -> Result<i64, SayBetterError>;
}

pub trait Clock: Send + Sync {
    fn now_ms(&self) -> i64;
}
