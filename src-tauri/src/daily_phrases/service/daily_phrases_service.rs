use crate::daily_phrases::domain::build_prompt::{translatable_sentence, BuildPrompt};
use crate::daily_phrases::domain::candidate::pick;
use crate::daily_phrases::domain::earlier::{result_of, review_of, MAX_EARLIER};
use crate::daily_phrases::domain::material::PhraseMaterial;
use crate::daily_phrases::domain::phrase_use::{uses_of, PhraseUse};
use crate::daily_phrases::domain::progress::{
    apply_answer, next_step, today_of, view_of, DailyPhrasesView, NextPhraseStep, PhraseEntry,
    PhraseStage, TodayPhrase,
};
use crate::daily_phrases::error::DailyPhrasesError;
use crate::daily_phrases::ports::{BuildTranslator, PhraseBook, PhraseSources, PhraseStore};
use crate::mistakes::domain::answer::has_words;
use crate::mistakes::domain::practice::InputKind;
use std::sync::{Arc, Mutex, MutexGuard};

type Job = Box<dyn FnOnce() + Send>;

pub fn spawn_translation_thread(job: Job) {
    std::thread::spawn(job);
}

#[derive(Clone)]
pub struct DailyPhrasesService {
    store: Arc<dyn PhraseStore>,
    sources: Arc<dyn PhraseSources>,
    book: Arc<dyn PhraseBook>,
    translator: Arc<dyn BuildTranslator>,
    spawn: Arc<dyn Fn(Job) + Send + Sync>,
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
        translator: Arc<dyn BuildTranslator>,
        spawn: impl Fn(Job) + Send + Sync + 'static,
        now_ms: fn() -> i64,
    ) -> Self {
        Self {
            store,
            sources,
            book,
            translator,
            spawn: Arc::new(spawn),
            now_ms,
            gate: Arc::default(),
        }
    }

    pub fn start(&self) -> Result<DailyPhrasesView, DailyPhrasesError> {
        let _gate = lock(&self.gate);
        let day = self.store.today()?;
        let now = (self.now_ms)();
        let mut entries = self.store.entries(&day)?;
        let mut translate = false;
        if entries.is_empty() {
            let taught = self.store.taught_before(&day)?;
            let picked = pick(&self.sources.candidates(now)?, &taught);
            let mut created = Vec::with_capacity(picked.len());
            for (position, material) in picked.into_iter().enumerate() {
                let card_id = self.book.save(&material.phrase, &material.meaning, &day)?;
                let position = u32::try_from(position).unwrap_or(u32::MAX);
                created.push(PhraseEntry::new(position, material, Some(card_id)));
            }
            entries = self.store.create(&day, &created, now)?;
            translate = true;
        }
        let mut earlier = self.store.earlier(&day)?;
        if earlier.is_empty() && !entries.iter().any(|entry| entry.met) {
            let due = self.store.due_earlier(&day, now, MAX_EARLIER)?;
            if !due.is_empty() {
                self.store.create_earlier(&day, &due, now)?;
                earlier = self.store.earlier(&day)?;
                translate = true;
            }
        }
        if translate {
            self.translate_prompts_in_background(day);
        }
        Ok(view_of(&entries, &earlier))
    }

    fn translate_prompts_in_background(&self, day: String) {
        let service = self.clone();
        (self.spawn)(Box::new(move || {
            if let Err(error) = service.translate_prompts(&day) {
                crate::diagnostics::log(
                    "daily_phrases",
                    format_args!("Build prompts stay in English: {error}"),
                );
            }
        }));
    }

    fn translate_prompts(&self, day: &str) -> Result<(), DailyPhrasesError> {
        let native_language = self.translator.native_language()?;
        let today = self.store.entries(day)?.into_iter().map(|entry| {
            (
                day.to_string(),
                entry.position,
                entry.material,
                entry.build_prompt,
            )
        });
        let earlier = self.store.earlier(day)?.into_iter().map(|entry| {
            (
                entry.source_day,
                entry.source_position,
                entry.material,
                entry.prompt,
            )
        });
        for (item_day, position, material, prompt) in today.chain(earlier) {
            if !prompt.is_native(&native_language) {
                self.translate_prompt(&item_day, position, &material, &native_language)?;
            }
        }
        Ok(())
    }

    fn translate_prompt(
        &self,
        day: &str,
        position: u32,
        material: &PhraseMaterial,
        native_language: &str,
    ) -> Result<(), DailyPhrasesError> {
        let Some(sentence) = translatable_sentence(material) else {
            return Ok(());
        };
        match self.translator.translate(sentence, native_language) {
            Ok(text) => self.store.save_build_prompt(
                day,
                position,
                &BuildPrompt::native(native_language, text),
            ),
            Err(error) => {
                crate::diagnostics::log(
                    "daily_phrases",
                    format_args!("Build prompt {day}/{position} stays in English: {error}"),
                );
                Ok(())
            }
        }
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
        let earlier = self.store.earlier(&day)?;
        if entry.is_done(stage) {
            return Ok(view_of(&entries, &earlier));
        }
        if next_step(&entries) != Some(NextPhraseStep { position, stage }) {
            return Err(DailyPhrasesError::NotNextStep);
        }
        let mut updated = entry.clone();
        apply_answer(&mut updated, stage, answer, input);
        self.store.save_progress(&day, &updated, (self.now_ms)())?;
        Ok(view_of(&self.store.entries(&day)?, &earlier))
    }

    pub fn answer_earlier(
        &self,
        position: u32,
        answer: Option<&str>,
        input: InputKind,
    ) -> Result<DailyPhrasesView, DailyPhrasesError> {
        if answer.is_some_and(|text| !has_words(text)) {
            return Err(DailyPhrasesError::EmptyAnswer);
        }
        let _gate = lock(&self.gate);
        let day = self.store.today()?;
        let earlier = self.store.earlier(&day)?;
        let entry = earlier
            .iter()
            .find(|entry| entry.position == position)
            .ok_or(DailyPhrasesError::PhraseNotFound(position))?;
        if entry.result.is_none() {
            let mut updated = entry.clone();
            let result = result_of(&updated.material, answer, input);
            if let Some(response) = review_of(&result) {
                self.book.review(updated.card_id, response)?;
            }
            updated.result = Some(result);
            self.store.save_earlier(&day, &updated, (self.now_ms)())?;
        }
        Ok(view_of(
            &self.store.entries(&day)?,
            &self.store.earlier(&day)?,
        ))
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
