use super::domain::build_prompt::BuildPrompt;
use super::domain::candidate::Candidate;
use super::domain::earlier::{EarlierEntry, EarlierPick};
use super::domain::progress::PhraseEntry;
use super::error::DailyPhrasesError;
use crate::learning::ReviewResponse;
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
    fn save_build_prompt(
        &self,
        day: &str,
        position: u32,
        prompt: &BuildPrompt,
    ) -> Result<(), DailyPhrasesError>;
    fn save_progress(
        &self,
        day: &str,
        entry: &PhraseEntry,
        now_ms: i64,
    ) -> Result<(), DailyPhrasesError>;
    fn due_earlier(
        &self,
        day: &str,
        now_ms: i64,
        limit: usize,
    ) -> Result<Vec<EarlierPick>, DailyPhrasesError>;
    fn earlier(&self, day: &str) -> Result<Vec<EarlierEntry>, DailyPhrasesError>;
    fn create_earlier(
        &self,
        day: &str,
        picks: &[EarlierPick],
        now_ms: i64,
    ) -> Result<(), DailyPhrasesError>;
    fn save_earlier(
        &self,
        day: &str,
        entry: &EarlierEntry,
        now_ms: i64,
    ) -> Result<(), DailyPhrasesError>;
}

pub trait PhraseSources: Send + Sync {
    fn candidates(&self, now_ms: i64) -> Result<Vec<Candidate>, DailyPhrasesError>;
}

pub trait PhraseBook: Send + Sync {
    fn save(&self, phrase: &str, meaning: &str, day: &str) -> Result<u64, DailyPhrasesError>;
    fn review(&self, card_id: u64, response: ReviewResponse) -> Result<(), DailyPhrasesError>;
}

pub trait BuildTranslator: Send + Sync {
    fn native_language(&self) -> Result<String, DailyPhrasesError>;
    fn translate(&self, sentence: &str, native_language: &str)
        -> Result<String, DailyPhrasesError>;
}
