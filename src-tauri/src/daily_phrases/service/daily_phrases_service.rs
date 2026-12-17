use crate::daily_phrases::domain::candidate::pick;
use crate::daily_phrases::domain::phrase_use::{uses_of, PhraseUse};
use crate::daily_phrases::domain::progress::{
    apply_answer, next_step, today_of, view_of, DailyPhrasesView, NextPhraseStep, PhraseEntry,
    PhraseStage, TodayPhrase,
};
use crate::daily_phrases::error::DailyPhrasesError;
use crate::daily_phrases::ports::{PhraseBook, PhraseSources, PhraseStore};
use crate::mistakes::domain::answer::has_words;
use crate::mistakes::domain::practice::InputKind;
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone)]
pub struct DailyPhrasesService {
    store: Arc<dyn PhraseStore>,
    sources: Arc<dyn PhraseSources>,
    book: Arc<dyn PhraseBook>,
    now_ms: fn() -> i64,
    gate: Arc<Mutex<()>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl DailyPhrasesService {
    pub fn new(
        store: Arc<dyn PhraseStore>,
        sources: Arc<dyn PhraseSources>,
        book: Arc<dyn PhraseBook>,
        now_ms: fn() -> i64,
    ) -> Self {
        Self {
            store,
            sources,
            book,
            now_ms,
            gate: Arc::default(),
        }
    }

    pub fn start(&self) -> Result<DailyPhrasesView, DailyPhrasesError> {
        let _gate = lock(&self.gate);
        let day = self.store.today()?;
        let existing = self.store.entries(&day)?;
        if !existing.is_empty() {
            return Ok(view_of(&existing));
        }
        let now = (self.now_ms)();
        let taught = self.store.taught_before(&day)?;
        let picked = pick(&self.sources.candidates(now)?, &taught);
        let mut entries = Vec::with_capacity(picked.len());
        for (position, material) in picked.into_iter().enumerate() {
            let card_id = self.book.save(&material.phrase, &material.meaning, &day)?;
            let position = u32::try_from(position).unwrap_or(u32::MAX);
            entries.push(PhraseEntry::new(position, material, Some(card_id)));
        }
        Ok(view_of(&self.store.create(&day, &entries, now)?))
    }

    pub fn answer(
        &self,
        position: u32,
        stage: PhraseStage,
        answer: Option<&str>,
        input: InputKind,
    ) -> Result<DailyPhrasesView, DailyPhrasesError> {
        if stage != PhraseStage::Meet && answer.is_some_and(|text| !has_words(text)) {
            return Err(DailyPhrasesError::EmptyAnswer);
        }
        let _gate = lock(&self.gate);
        let day = self.store.today()?;
        let entries = self.store.entries(&day)?;
        if entries.is_empty() {
            return Err(DailyPhrasesError::NotStarted);
        }
        let entry = entries
            .iter()
            .find(|entry| entry.position == position)
            .ok_or(DailyPhrasesError::PhraseNotFound(position))?;
        if entry.is_done(stage) {
            return Ok(view_of(&entries));
        }
        if next_step(&entries) != Some(NextPhraseStep { position, stage }) {
            return Err(DailyPhrasesError::NotNextStep);
        }
        let mut updated = entry.clone();
        apply_answer(&mut updated, stage, answer, input);
        self.store.save_progress(&day, &updated, (self.now_ms)())?;
        Ok(view_of(&self.store.entries(&day)?))
    }

    pub fn today(&self) -> Result<Vec<TodayPhrase>, DailyPhrasesError> {
        let day = self.store.today()?;
        Ok(today_of(&self.store.entries(&day)?))
    }

    pub fn used_in(&self, texts: &[String]) -> Result<Vec<PhraseUse>, DailyPhrasesError> {
        let day = self.store.today()?;
        Ok(uses_of(&self.store.entries(&day)?, texts))
    }
}
