use crate::mistakes::domain::answer::has_words;
use crate::mistakes::domain::ladder::schedule;
use crate::mistakes::domain::lock_in::item_at;
use crate::mistakes::domain::lock_in::LockInItem;
use crate::mistakes::domain::practice::{InputKind, Rejection};
use crate::mistakes::domain::self_fix::{judge_fix, prompt_of, result_of, DebriefSelfFix};
use crate::mistakes::error::MistakesError;
use crate::mistakes::ports::{Clock, LockInStore, MistakesNotifier, NewSelfFix};
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone)]
pub struct SelfFixService {
    store: Arc<dyn LockInStore>,
    notifier: Arc<dyn MistakesNotifier>,
    clock: Arc<dyn Clock>,
    gate: Arc<Mutex<()>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl SelfFixService {
    pub fn new(
        store: Arc<dyn LockInStore>,
        notifier: Arc<dyn MistakesNotifier>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            store,
            notifier,
            clock,
            gate: Arc::default(),
        }
    }

    pub fn get(
        &self,
        session_id: u64,
        sequence: i64,
    ) -> Result<Option<DebriefSelfFix>, MistakesError> {
        let Some(item) = self.item(session_id, sequence)? else {
            return Ok(None);
        };
        Ok(Some(self.view(&item, session_id, sequence)?))
    }

    pub fn answer(
        &self,
        session_id: u64,
        sequence: i64,
        answer: Option<&str>,
        input: InputKind,
    ) -> Result<Option<DebriefSelfFix>, MistakesError> {
        if answer.is_some_and(|text| !has_words(text)) {
            return Err(MistakesError::Rejected(Rejection::EmptyAnswer));
        }
        let _gate = lock(&self.gate);
        let Some(item) = self.item(session_id, sequence)? else {
            return Ok(None);
        };
        if self.store.self_fix(session_id, sequence)?.is_none() {
            self.save(&item, session_id, sequence, answer, input)?;
        }
        Ok(Some(self.view(&item, session_id, sequence)?))
    }

    fn item(&self, session_id: u64, sequence: i64) -> Result<Option<LockInItem>, MistakesError> {
        Ok(item_at(
            self.store.candidates(session_id)?.candidates,
            sequence,
        ))
    }

    fn save(
        &self,
        item: &LockInItem,
        session_id: u64,
        sequence: i64,
        answer: Option<&str>,
        input: InputKind,
    ) -> Result<(), MistakesError> {
        let now = self.clock.now_ms();
        let given = answer.map(str::trim).unwrap_or_default();
        let passed = answer.is_some() && judge_fix(item, given, input).passes();
        let mut new_step = None;
        let mut update = None;
        if passed {
            if let Some(progress) = self.store.ladder_progress(item.mistake_id)? {
                let offset = self.store.local_offset_ms(now)?;
                let moved = schedule(progress, progress.ladder_step, true, now, offset);
                new_step = Some(moved.ladder_step);
                update = Some(moved);
            }
        }
        let saved = self.store.save_self_fix(
            &NewSelfFix {
                session_id,
                sequence,
                mistake_id: item.mistake_id,
                input: answer.map(|_| input),
                answer: given.to_string(),
                passed,
                new_step,
                created_at: now,
            },
            update,
        )?;
        if saved && passed {
            self.notifier.updated(0);
        }
        Ok(())
    }

    fn view(
        &self,
        item: &LockInItem,
        session_id: u64,
        sequence: i64,
    ) -> Result<DebriefSelfFix, MistakesError> {
        let stored = self.store.self_fix(session_id, sequence)?;
        Ok(DebriefSelfFix {
            prompt: prompt_of(item),
            result: stored.map(|stored| {
                result_of(
                    item,
                    &stored.answer,
                    stored.input,
                    stored.passed,
                    stored.new_step,
                )
            }),
        })
    }
}
