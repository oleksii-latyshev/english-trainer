use crate::mistakes::domain::answer::has_words;
use crate::mistakes::domain::lock_in::{
    attempt_passes, finishing_moves, next_card, select_items, LockInAttempt, LockInRecord,
    FIX_ROUND,
};
use crate::mistakes::domain::lock_in_view::{
    offer_of, result_of, view_of, LockInAnswered, LockInOffer, LockInView,
};
use crate::mistakes::domain::practice::{InputKind, Rejection};
use crate::mistakes::domain::say_again::{heard_fix, HeardFix};
use crate::mistakes::error::MistakesError;
use crate::mistakes::ports::{
    Clock, LockInFinish, LockInStore, MistakesNotifier, NewLockInAttempt,
};
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone)]
pub struct LockInService {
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

impl LockInService {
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

    pub fn offer(&self, session_id: u64) -> Result<Option<LockInOffer>, MistakesError> {
        if let Some(record) = self.store.lock_in_of(session_id)? {
            return Ok(Some(offer_of(session_id, &record.items, Some(&record))));
        }
        let found = self.store.candidates(session_id)?;
        let items = select_items(found.candidates, &found.relapsed);
        Ok((!items.is_empty()).then(|| offer_of(session_id, &items, None)))
    }

    pub fn heard_again(
        &self,
        session_id: u64,
        transcript: &str,
    ) -> Result<Vec<HeardFix>, MistakesError> {
        let items = match self.store.lock_in_of(session_id)? {
            Some(record) => record.items,
            None => {
                let found = self.store.candidates(session_id)?;
                select_items(found.candidates, &found.relapsed)
            }
        };
        Ok(items
            .iter()
            .map(|item| heard_fix(item, transcript))
            .collect())
    }

    pub fn start(&self, session_id: u64) -> Result<LockInView, MistakesError> {
        let _gate = lock(&self.gate);
        if let Some(record) = self.store.lock_in_of(session_id)? {
            return self.view(&record);
        }
        let found = self.store.candidates(session_id)?;
        let items = select_items(found.candidates, &found.relapsed);
        if items.is_empty() {
            return Err(MistakesError::NothingToPractice);
        }
        let record = self
            .store
            .create_lock_in(session_id, &items, self.clock.now_ms())?;
        self.notifier.updated(0);
        self.view(&record)
    }

    pub fn answer(
        &self,
        lock_in_id: u64,
        answer: &str,
        input: InputKind,
    ) -> Result<LockInAnswered, MistakesError> {
        if !has_words(answer) {
            return Err(MistakesError::Rejected(Rejection::EmptyAnswer));
        }
        self.record(lock_in_id, answer, Some(input))
    }

    pub fn show(&self, lock_in_id: u64) -> Result<LockInAnswered, MistakesError> {
        self.record(lock_in_id, "", None)
    }

    fn record(
        &self,
        lock_in_id: u64,
        answer: &str,
        input: Option<InputKind>,
    ) -> Result<LockInAnswered, MistakesError> {
        let _gate = lock(&self.gate);
        let record = self.open_record(lock_in_id)?;
        if record.finished_at.is_some() {
            return Err(MistakesError::LockInFinished);
        }
        let card =
            next_card(&record.items, &record.attempts).ok_or(MistakesError::LockInFinished)?;
        if input.is_none() && card.round != FIX_ROUND {
            return Err(MistakesError::Rejected(Rejection::AlreadyAnswered));
        }
        let item = record
            .items
            .get(card.index)
            .ok_or(MistakesError::LockInFinished)?;
        let passed = attempt_passes(item, card.round, answer, input);
        let now = self.clock.now_ms();
        let attempt = NewLockInAttempt {
            lock_in_id,
            round: card.round,
            mistake_id: item.mistake_id,
            try_number: card.try_number,
            input,
            answer: answer.trim().to_string(),
            passed,
            created_at: now,
        };
        let mut attempts = record.attempts.clone();
        attempts.push(LockInAttempt {
            id: 0,
            round: attempt.round,
            mistake_id: attempt.mistake_id,
            try_number: attempt.try_number,
            answer: attempt.answer.clone(),
            passed,
            created_at: now,
        });
        let is_last = next_card(&record.items, &attempts).is_none();
        let finish = if is_last {
            Some(self.finish_plan(&record, &attempts, now)?)
        } else {
            None
        };
        self.store.record_attempt(&attempt, finish.as_ref())?;
        if is_last {
            self.notifier.updated(0);
        }
        let result = result_of(item, card, passed, &attempt.answer, input);
        let view = self.view(&self.open_record(lock_in_id)?)?;
        Ok(LockInAnswered { result, view })
    }

    fn open_record(&self, lock_in_id: u64) -> Result<LockInRecord, MistakesError> {
        self.store
            .lock_in(lock_in_id)?
            .ok_or(MistakesError::LockInNotFound(lock_in_id))
    }

    fn finish_plan(
        &self,
        record: &LockInRecord,
        attempts: &[LockInAttempt],
        now_ms: i64,
    ) -> Result<LockInFinish, MistakesError> {
        let mut progress = Vec::with_capacity(record.items.len());
        for item in &record.items {
            if let Some(found) = self.store.ladder_progress(item.mistake_id)? {
                progress.push((item.mistake_id, found));
            }
        }
        let offset = self.store.local_offset_ms(now_ms)?;
        Ok(LockInFinish {
            finished_at: now_ms,
            moves: finishing_moves(&record.items, attempts, &progress, now_ms, offset),
        })
    }

    fn view(&self, record: &LockInRecord) -> Result<LockInView, MistakesError> {
        let mut steps = Vec::new();
        if record.finished_at.is_some() {
            for item in &record.items {
                if let Some(progress) = self.store.ladder_progress(item.mistake_id)? {
                    steps.push((item.mistake_id, progress.ladder_step));
                }
            }
        }
        Ok(view_of(record, &steps))
    }
}
