use crate::mistakes::domain::answer::has_words;
use crate::mistakes::domain::fix_yesterday::{
    check_request, fix_outcome, said_aloud, select_fix_items, view_of, FixAttempt, FixEntry,
    FixOutcome, FixYesterdayView, SettledFix,
};
use crate::mistakes::domain::ladder::{next_local_day_start, schedule, ScheduleUpdate};
use crate::mistakes::domain::lock_in::LockInItem;
use crate::mistakes::domain::practice::{InputKind, Rejection};
use crate::mistakes::error::MistakesError;
use crate::mistakes::ports::{AnswerChecker, Clock, FixYesterdayStore, MistakesNotifier};
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone)]
pub struct FixYesterdayService {
    store: Arc<dyn FixYesterdayStore>,
    checker: Arc<dyn AnswerChecker>,
    notifier: Arc<dyn MistakesNotifier>,
    clock: Arc<dyn Clock>,
    gate: Arc<Mutex<()>>,
    checking: Arc<Mutex<()>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl FixYesterdayService {
    pub fn new(
        store: Arc<dyn FixYesterdayStore>,
        checker: Arc<dyn AnswerChecker>,
        notifier: Arc<dyn MistakesNotifier>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            store,
            checker,
            notifier,
            clock,
            gate: Arc::default(),
            checking: Arc::default(),
        }
    }

    pub fn start(&self) -> Result<FixYesterdayView, MistakesError> {
        let _gate = lock(&self.gate);
        let day = self.store.today()?;
        Ok(view_of(&self.entries(&day)?))
    }

    pub fn answer(
        &self,
        position: u32,
        answer: Option<&str>,
        input: InputKind,
    ) -> Result<FixYesterdayView, MistakesError> {
        if answer.is_some_and(|text| !has_words(text)) {
            return Err(MistakesError::Rejected(Rejection::EmptyAnswer));
        }
        let _gate = lock(&self.gate);
        let day = self.store.today()?;
        let entries = self.entries(&day)?;
        let entry = find(&entries, position)?;
        if entry.fix.is_none() {
            self.save_fix(&day, entry, answer, input)?;
        }
        Ok(view_of(&self.store.fix_entries(&day)?))
    }

    pub fn settle_checks(&self) -> Result<(), MistakesError> {
        let _checking = lock(&self.checking);
        let day = self.store.today()?;
        let mut outcome = Ok(());
        for entry in self.store.fix_entries(&day)? {
            let Some(fix) = &entry.fix else { continue };
            if fix.outcome == FixOutcome::Checking {
                if let Err(error) = self.settle(&day, &entry, &fix.answer) {
                    outcome = Err(error);
                }
            }
        }
        outcome
    }

    fn settle(&self, day: &str, entry: &FixEntry, answer: &str) -> Result<(), MistakesError> {
        let verdict = self
            .checker
            .check(&check_request(&entry.item, answer))
            .map_err(|_| MistakesError::CheckFailed)?;
        let _gate = lock(&self.gate);
        let update = if verdict.passed {
            self.schedule_for(entry, true)?
        } else {
            None
        };
        let settled = SettledFix {
            passed: verdict.passed,
            note: verdict.note,
            new_step: update.map(|moved| moved.ladder_step),
        };
        if self.store.settle_fix(day, entry, &settled, update)? {
            self.notifier.updated(0);
        }
        Ok(())
    }

    fn schedule_for(
        &self,
        entry: &FixEntry,
        passed: bool,
    ) -> Result<Option<ScheduleUpdate>, MistakesError> {
        let Some(progress) = self
            .store
            .ladder_progress(entry.item.mistake_id)?
            .filter(|progress| progress.fixed_at.is_none())
        else {
            return Ok(None);
        };
        let now = self.clock.now_ms();
        let offset = self.store.local_offset_ms(now)?;
        Ok(Some(schedule(
            progress,
            progress.ladder_step,
            passed,
            now,
            offset,
        )))
    }

    pub fn say(
        &self,
        position: u32,
        transcript: Option<&str>,
    ) -> Result<FixYesterdayView, MistakesError> {
        let _gate = lock(&self.gate);
        let day = self.store.today()?;
        let entries = self.entries(&day)?;
        let entry = find(&entries, position)?;
        if entry.fix.is_some() && entry.said.is_none() {
            let said = said_aloud(&entry.item, transcript);
            self.store
                .save_said(&day, position, &said, self.clock.now_ms())?;
        }
        Ok(view_of(&self.store.fix_entries(&day)?))
    }

    pub fn came_back(&self, mistake_ids: &[u64]) -> Result<(), MistakesError> {
        let _gate = lock(&self.gate);
        let now = self.clock.now_ms();
        let offset = self.store.local_offset_ms(now)?;
        let mut changed = false;
        for mistake_id in mistake_ids {
            if let Some(progress) = self.store.ladder_progress(*mistake_id)? {
                if progress.fixed_at.is_none() {
                    let miss = schedule(progress, progress.ladder_step, false, now, offset);
                    self.store.record_miss(*mistake_id, &miss)?;
                    changed = true;
                }
            }
        }
        if changed {
            self.notifier.updated(0);
        }
        Ok(())
    }

    pub fn tomorrow(&self) -> Result<Vec<LockInItem>, MistakesError> {
        let now = self.clock.now_ms();
        let offset = self.store.local_offset_ms(now)?;
        let day = self.store.tomorrow()?;
        Ok(select_fix_items(
            self.store
                .fix_candidates(&day, next_local_day_start(now, offset))?,
        ))
    }

    fn entries(&self, day: &str) -> Result<Vec<FixEntry>, MistakesError> {
        let existing = self.store.fix_entries(day)?;
        if !existing.is_empty() {
            return Ok(existing);
        }
        let now = self.clock.now_ms();
        let items = select_fix_items(self.store.fix_candidates(day, now)?);
        if items.is_empty() {
            return Ok(Vec::new());
        }
        self.store.create_fix_entries(day, &items, now)
    }

    fn save_fix(
        &self,
        day: &str,
        entry: &FixEntry,
        answer: Option<&str>,
        input: InputKind,
    ) -> Result<(), MistakesError> {
        let now = self.clock.now_ms();
        let outcome = fix_outcome(&entry.item, answer, input);
        let passed = outcome == FixOutcome::Passed;
        let update = self.schedule_for(entry, passed)?;
        let fix = FixAttempt {
            input: answer.map(|_| input),
            answer: answer.map(str::trim).unwrap_or_default().to_string(),
            outcome,
            new_step: update.filter(|_| passed).map(|moved| moved.ladder_step),
            check_note: None,
        };
        if self.store.save_fix(day, entry, &fix, update, now)? {
            self.notifier.updated(0);
        }
        Ok(())
    }
}

fn find(entries: &[FixEntry], position: u32) -> Result<&FixEntry, MistakesError> {
    entries
        .iter()
        .find(|entry| entry.position == position)
        .ok_or(MistakesError::ExerciseNotFound(position))
}
