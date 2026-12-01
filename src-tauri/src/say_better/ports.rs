use super::domain::schedule::Review;
use super::domain::selection::Candidate;
use super::error::SayBetterError;

pub trait ReviewStore: Send + Sync {
    fn candidates(&self, before_ms: i64) -> Result<Vec<Candidate>, SayBetterError>;
    fn candidate(
        &self,
        session_id: u64,
        sequence: usize,
        before_ms: i64,
    ) -> Result<Option<Candidate>, SayBetterError>;
    fn session_candidates(&self, session_id: u64) -> Result<Vec<Candidate>, SayBetterError>;
    fn candidates_since(&self, since_ms: i64) -> Result<Vec<Candidate>, SayBetterError>;
    fn any_candidate(
        &self,
        session_id: u64,
        sequence: usize,
    ) -> Result<Option<Candidate>, SayBetterError>;
    fn save(&self, session_id: u64, sequence: usize, review: &Review)
        -> Result<(), SayBetterError>;
    fn utc_offset_ms(&self, at_ms: i64) -> Result<i64, SayBetterError>;
}

pub trait Clock: Send + Sync {
    fn now_ms(&self) -> i64;
}
