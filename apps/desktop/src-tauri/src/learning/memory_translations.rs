use super::error::LearningError;
use super::models::{CardTranslation, PhraseCardRecord};
use super::ports::{CardTranslator, LearningStore};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

const MAX_CONTEXT_CHARS: usize = 500;

type Job = Box<dyn FnOnce() + Send>;
type Spawn = dyn Fn(Job) + Send + Sync;

pub fn spawn_translation_thread(job: Job) {
    std::thread::spawn(job);
}

struct Inner {
    store: Arc<dyn LearningStore>,
    translator: Arc<dyn CardTranslator>,
    spawn: Arc<Spawn>,
    on_filled: Arc<dyn Fn(usize) + Send + Sync>,
    in_flight: AtomicBool,
}

#[derive(Clone)]
pub struct MemoryTranslations {
    inner: Arc<Inner>,
}

impl MemoryTranslations {
    pub fn new(
        store: impl LearningStore + 'static,
        translator: impl CardTranslator + 'static,
        spawn: impl Fn(Job) + Send + Sync + 'static,
        on_filled: impl Fn(usize) + Send + Sync + 'static,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                store: Arc::new(store),
                translator: Arc::new(translator),
                spawn: Arc::new(spawn),
                on_filled: Arc::new(on_filled),
                in_flight: AtomicBool::new(false),
            }),
        }
    }

    pub fn fill_in_background(&self) {
        if self.inner.in_flight.swap(true, Ordering::AcqRel) {
            return;
        }
        let service = self.clone();
        (self.inner.spawn)(Box::new(move || {
            let filled = service.fill();
            service.inner.in_flight.store(false, Ordering::Release);
            match filled {
                Ok(0) => {}
                Ok(translated) => (service.inner.on_filled)(translated),
                Err(error) => crate::diagnostics::log(
                    "memory",
                    format_args!("Could not translate the Memory phrases: {error}"),
                ),
            }
        }));
    }

    pub fn fill(&self) -> Result<usize, LearningError> {
        let native_language = self.inner.translator.native_language()?;
        let cards = self.inner.store.memory()?.phrase_cards;
        let mut translated = 0;
        for card in cards
            .iter()
            .filter(|card| needs_translation(card, &native_language))
        {
            let Some(translation) = self.inner.translator.translate(
                &card.phrase,
                context_of(card),
                &native_language,
            )?
            else {
                continue;
            };
            self.inner.store.save_translation(
                card.id,
                &CardTranslation {
                    native_language: native_language.clone(),
                    translation,
                },
            )?;
            translated += 1;
        }
        Ok(translated)
    }
}

fn needs_translation(card: &PhraseCardRecord, native_language: &str) -> bool {
    card.translation
        .as_ref()
        .is_none_or(|stored| stored.native_language != native_language)
}

fn context_of(card: &PhraseCardRecord) -> &str {
    if card.meaning_or_note.chars().count() <= MAX_CONTEXT_CHARS {
        &card.meaning_or_note
    } else {
        ""
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::{test_memory::TestMemory, CardOrigin, SessionLearningStore};
    use std::sync::Mutex;

    #[derive(Clone, Default)]
    struct FakeTranslator {
        language: Arc<Mutex<String>>,
        calls: Arc<Mutex<Vec<String>>>,
        failing: Arc<AtomicBool>,
    }

    impl CardTranslator for FakeTranslator {
        fn native_language(&self) -> Result<String, LearningError> {
            Ok(self.language.lock().unwrap().clone())
        }

        fn translate(
            &self,
            phrase: &str,
            context: &str,
            native_language: &str,
        ) -> Result<Option<String>, LearningError> {
            self.calls
                .lock()
                .unwrap()
                .push(format!("{phrase}|{context}"));
            if self.failing.load(Ordering::Acquire) {
                return Err(LearningError::Translation(
                    crate::translation::TranslationError::new(
                        crate::translation::TranslationErrorCode::Unavailable,
                        "Translation is not available.",
                    ),
                ));
            }
            Ok((phrase != "too long to look up").then(|| format!("{native_language}: {phrase}")))
        }
    }

    fn setting(language: &str) -> FakeTranslator {
        let translator = FakeTranslator::default();
        *translator.language.lock().unwrap() = language.into();
        translator
    }

    fn translations(memory: &TestMemory, translator: &FakeTranslator) -> MemoryTranslations {
        MemoryTranslations::new(
            SessionLearningStore::new(memory.sessions.clone()),
            translator.clone(),
            |job: Job| job(),
            |_| {},
        )
    }

    fn save(memory: &TestMemory, phrase: &str) {
        memory
            .learning
            .save_phrase(phrase, "A meaning.", None, None, CardOrigin::OtherApp)
            .unwrap();
    }

    fn translation_of(memory: &TestMemory, phrase: &str) -> Option<CardTranslation> {
        memory
            .learning
            .memory()
            .unwrap()
            .phrase_cards
            .into_iter()
            .find(|card| card.phrase == phrase)
            .and_then(|card| card.translation)
    }

    #[test]
    fn each_card_is_translated_once_and_kept() {
        let memory = TestMemory::open();
        save(&memory, "keep track of");
        save(&memory, "ballpark figure");
        let translator = setting("uk");
        let service = translations(&memory, &translator);

        assert_eq!(service.fill().unwrap(), 2);
        assert_eq!(service.fill().unwrap(), 0);

        assert_eq!(translator.calls.lock().unwrap().len(), 2);
        assert!(translator
            .calls
            .lock()
            .unwrap()
            .contains(&"keep track of|A meaning.".to_string()));
        assert_eq!(
            translation_of(&memory, "keep track of"),
            Some(CardTranslation {
                native_language: "uk".into(),
                translation: "uk: keep track of".into(),
            })
        );
    }

    #[test]
    fn a_new_native_language_translates_again() {
        let memory = TestMemory::open();
        save(&memory, "keep track of");
        let translator = setting("uk");
        let service = translations(&memory, &translator);
        service.fill().unwrap();

        *translator.language.lock().unwrap() = "de".into();
        assert_eq!(service.fill().unwrap(), 1);

        assert_eq!(
            translation_of(&memory, "keep track of").map(|stored| stored.translation),
            Some("de: keep track of".into())
        );
    }

    #[test]
    fn a_phrase_the_lookup_cannot_take_is_skipped_without_stopping_the_rest() {
        let memory = TestMemory::open();
        save(&memory, "too long to look up");
        save(&memory, "keep track of");
        let translator = setting("uk");

        assert_eq!(translations(&memory, &translator).fill().unwrap(), 1);

        assert_eq!(translation_of(&memory, "too long to look up"), None);
        assert!(translation_of(&memory, "keep track of").is_some());
    }

    #[test]
    fn a_failed_translation_stops_the_run_and_keeps_nothing() {
        let memory = TestMemory::open();
        save(&memory, "keep track of");
        save(&memory, "ballpark figure");
        let translator = setting("uk");
        translator.failing.store(true, Ordering::Release);

        assert!(translations(&memory, &translator).fill().is_err());

        assert_eq!(translator.calls.lock().unwrap().len(), 1);
        assert_eq!(translation_of(&memory, "keep track of"), None);
    }

    #[test]
    fn a_second_kick_while_one_runs_starts_nothing() {
        let memory = TestMemory::open();
        save(&memory, "keep track of");
        let translator = setting("uk");
        let jobs: Arc<Mutex<Vec<Job>>> = Arc::default();
        let queued = jobs.clone();
        let service = MemoryTranslations::new(
            SessionLearningStore::new(memory.sessions.clone()),
            translator.clone(),
            move |job: Job| queued.lock().unwrap().push(job),
            |_| {},
        );

        service.fill_in_background();
        service.fill_in_background();
        assert_eq!(jobs.lock().unwrap().len(), 1);
        let job = jobs.lock().unwrap().pop().unwrap();
        job();
        service.fill_in_background();

        assert_eq!(jobs.lock().unwrap().len(), 1);
        assert!(translation_of(&memory, "keep track of").is_some());
    }

    #[test]
    fn a_background_run_announces_only_new_translations() {
        let memory = TestMemory::open();
        save(&memory, "keep track of");
        save(&memory, "ballpark figure");
        let announced: Arc<Mutex<Vec<usize>>> = Arc::default();
        let heard = announced.clone();
        let service = MemoryTranslations::new(
            SessionLearningStore::new(memory.sessions.clone()),
            setting("uk"),
            |job: Job| job(),
            move |translated| heard.lock().unwrap().push(translated),
        );

        service.fill_in_background();
        service.fill_in_background();

        assert_eq!(*announced.lock().unwrap(), vec![2]);
    }
}
