use super::domain::candidate::Candidate;
use super::domain::progress::PhraseEntry;
use super::error::DailyPhrasesError;
use std::collections::HashSet;

pub trait PhraseStore: Send + Sync {
    fn today(&self) -> Result<String, DailyPhrasesError>;
    fn entries(&self, day: &str) -> Result<Vec<PhraseEntry>, DailyPhrasesError>;
    fn taught_before(&self, day: &str) -> Result<HashSet<String>, DailyPhrasesError>;
    fn create(
        &self,
        day: &str,
        entries: &[PhraseEntry],
        now_ms: i64,
    ) -> Result<Vec<PhraseEntry>, DailyPhrasesError>;
    fn save_progress(
        &self,
        day: &str,
        entry: &PhraseEntry,
        now_ms: i64,
    ) -> Result<(), DailyPhrasesError>;
}

pub trait PhraseSources: Send + Sync {
    fn candidates(&self, now_ms: i64) -> Result<Vec<Candidate>, DailyPhrasesError>;
}

pub trait PhraseBook: Send + Sync {
    fn save(&self, phrase: &str, meaning: &str, day: &str) -> Result<u64, DailyPhrasesError>;
}
