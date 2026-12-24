use crate::mistakes::domain::answer::has_words;
use crate::mistakes::domain::typed_diff::DiffWord;
use crate::phrase_drill::domain::check::{check_fill, check_say, SayWord};
use crate::phrase_drill::domain::run::{
    comes_back, next_step, snapshot_items, DrillState, DrillStep, StepAttempt, RECENT_MS,
};
use crate::phrase_drill::domain::translation::PhraseTranslation;
use crate::phrase_drill::domain::view::{
    empty_view, next_view, view_of, PhraseDrillAnswered, PhraseDrillView,
};
use crate::phrase_drill::error::PhraseDrillError;
use crate::phrase_drill::ports::{Clock, DrillKick, DrillNotifier, DrillStore, PhraseTranslator};
use std::sync::{Arc, Mutex, MutexGuard};

const MAX_ANSWER_CHARS: usize = 400;

#[derive(Clone)]
pub struct DrillService {
    store: Arc<dyn DrillStore>,
    kicker: Arc<dyn DrillKick>,
    notifier: Arc<dyn DrillNotifier>,
    clock: Arc<dyn Clock>,
    translator: Arc<dyn PhraseTranslator>,
    gate: Arc<Mutex<()>>,
}

#[derive(Default)]
struct Checked {
    passed: bool,
    diff: Vec<DiffWord>,
    words: Vec<SayWord>,
    heard: Option<String>,
    expected: Option<String>,
}

impl Checked {
    fn passed() -> Self {
        Self {
            passed: true,
            ..Self::default()
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl DrillService {
    pub fn new(
        store: Arc<dyn DrillStore>,
        kicker: Arc<dyn DrillKick>,
        notifier: Arc<dyn DrillNotifier>,
        clock: Arc<dyn Clock>,
        translator: Arc<dyn PhraseTranslator>,
    ) -> Self {
        Self {
            store,
            kicker,
            notifier,
            clock,
            translator,
            gate: Arc::default(),
        }
    }

    pub fn start(&self, session_id: Option<u64>) -> Result<PhraseDrillView, PhraseDrillError> {
        if let Some(session_id) = session_id {
            return self.view(session_id);
        }
        let since_ms = self.clock.now_ms() - RECENT_MS;
        for session_id in self.store.ready_sessions(since_ms)? {
            let view = self.view(session_id)?;
            if view.state == DrillState::Ready && view.next.is_some() {
                return Ok(view);
            }
        }
        Ok(empty_view(None, DrillState::Empty))
    }

    pub fn retry(&self, session_id: u64) -> Result<PhraseDrillView, PhraseDrillError> {
        let reset = self.store.reset_failed(session_id, self.clock.now_ms())?;
        if reset > 0 {
            self.kicker.kick();
            self.notifier.changed(session_id, DrillState::Preparing);
        }
        self.view(session_id)
    }

    pub fn answer(
        &self,
        session_id: u64,
        item: u32,
        step: DrillStep,
        try_number: u8,
        answer: &str,
    ) -> Result<PhraseDrillAnswered, PhraseDrillError> {
        let _gate = lock(&self.gate);
        let drills = self.store.drills(session_id)?;
        let attempts = self.store.attempts(session_id)?;
        let snapshot = snapshot_items(&drills, &attempts);
        let keys: Vec<String> = snapshot.iter().map(|drill| drill.key.clone()).collect();
        let next = next_step(&keys, &attempts).ok_or(PhraseDrillError::NotNextStep)?;
        let index = usize::try_from(item).unwrap_or(usize::MAX);
        if next.item != index || next.step != step || next.try_number != try_number {
            return Err(PhraseDrillError::NotNextStep);
        }
        let answer = answer.trim();
        if answer.chars().count() > MAX_ANSWER_CHARS
            || (step != DrillStep::Learn && !has_words(answer))
        {
            return Err(PhraseDrillError::InvalidAnswer);
        }
        let drill = snapshot.get(index).ok_or(PhraseDrillError::NotFound)?;
        let content = drill.content.as_ref().ok_or(PhraseDrillError::NotFound)?;
        let checked = match step {
            DrillStep::Learn => Checked::passed(),
            DrillStep::Fill => {
                let check = check_fill(&content.gap.answer, answer);
                Checked {
                    passed: check.passed,
                    diff: check.diff,
                    expected: Some(content.gap.answer.clone()),
                    ..Checked::default()
                }
            }
            DrillStep::Say => {
                let check = check_say(&content.forms, answer);
                Checked {
                    passed: check.passed,
                    words: check.words,
                    heard: Some(answer.to_string()),
                    expected: Some(drill.phrase.clone()),
                    ..Checked::default()
                }
            }
        };
        let attempt = StepAttempt {
            phrase_key: drill.key.clone(),
            step,
            try_number,
            passed: checked.passed,
            created_at: self.clock.now_ms(),
        };
        self.store.record_attempt(session_id, &attempt)?;
        let mut attempts = attempts;
        attempts.push(attempt);
        let following = next_step(&keys, &attempts);
        Ok(PhraseDrillAnswered {
            passed: checked.passed,
            diff: checked.diff,
            words: checked.words,
            heard: checked.heard,
            expected: checked.expected,
            comes_back: comes_back(step, try_number, checked.passed),
            next: next_view(following),
        })
    }

    pub fn translate(
        &self,
        session_id: u64,
        item: u32,
    ) -> Result<PhraseTranslation, PhraseDrillError> {
        let drills = self.store.drills(session_id)?;
        let attempts = self.store.attempts(session_id)?;
        let snapshot = snapshot_items(&drills, &attempts);
        let index = usize::try_from(item).unwrap_or(usize::MAX);
        let drill = snapshot.get(index).ok_or(PhraseDrillError::NotFound)?;
        let native_language = self.translator.native_language()?;
        let cached = self.store.translation(session_id, &drill.key)?;
        if let Some(cached) = cached.filter(|cached| cached.native_language == native_language) {
            return Ok(cached);
        }
        let context = drill
            .content
            .as_ref()
            .and_then(|content| content.examples.first())
            .map_or("", String::as_str);
        let translation = PhraseTranslation {
            translation: self
                .translator
                .translate(&drill.phrase, context, &native_language)?,
            native_language,
        };
        self.store
            .save_translation(session_id, &drill.key, &translation)?;
        Ok(translation)
    }

    fn view(&self, session_id: u64) -> Result<PhraseDrillView, PhraseDrillError> {
        let drills = self.store.drills(session_id)?;
        if drills.is_empty() {
            return match self.store.phrase_count(session_id)? {
                Some(0) => Ok(empty_view(Some(session_id), DrillState::Empty)),
                _ => {
                    self.kicker.kick();
                    Ok(empty_view(Some(session_id), DrillState::Preparing))
                }
            };
        }
        let attempts = self.store.attempts(session_id)?;
        let view = view_of(session_id, &drills, &attempts);
        if view.state == DrillState::Preparing {
            self.kicker.kick();
        }
        Ok(view)
    }
}
