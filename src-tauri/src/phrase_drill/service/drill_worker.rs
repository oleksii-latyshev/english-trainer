use crate::phrase_drill::domain::content::validate_batch;
use crate::phrase_drill::domain::run::{state_of, RECENT_MS};
use crate::phrase_drill::error::{DrillProviderError, PhraseDrillError};
use crate::phrase_drill::ports::{
    Clock, DrillNotifier, DrillProvider, DrillSave, DrillStore, SessionWork,
};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchOutcome {
    Idle,
    Processed,
    QuotaPaused,
}

#[derive(Clone)]
pub struct DrillWorker {
    store: Arc<dyn DrillStore>,
    provider: Arc<dyn DrillProvider>,
    notifier: Arc<dyn DrillNotifier>,
    clock: Arc<dyn Clock>,
}

impl DrillWorker {
    pub fn new(
        store: Arc<dyn DrillStore>,
        provider: Arc<dyn DrillProvider>,
        notifier: Arc<dyn DrillNotifier>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            store,
            provider,
            notifier,
            clock,
        }
    }

    pub fn run_batch(&self) -> Result<BatchOutcome, PhraseDrillError> {
        let now = self.clock.now_ms();
        let Some(work) = self.store.next_work(now - RECENT_MS)? else {
            return Ok(BatchOutcome::Idle);
        };
        let saves = match self.provider.generate(&work.phrases) {
            Ok(raw) => {
                let validated = validate_batch(&work.phrases, &raw);
                validated
                    .ready
                    .into_iter()
                    .map(|(phrase, content)| DrillSave {
                        phrase,
                        content: Some(content),
                    })
                    .chain(validated.rejected.into_iter().map(|phrase| DrillSave {
                        phrase,
                        content: None,
                    }))
                    .collect()
            }
            Err(DrillProviderError::QuotaExhausted) => return Ok(BatchOutcome::QuotaPaused),
            Err(DrillProviderError::Failed) => failed_all(&work),
        };
        self.store.save(work.session_id, &saves, now)?;
        let state = state_of(&self.store.drills(work.session_id)?);
        self.notifier.changed(work.session_id, state);
        Ok(BatchOutcome::Processed)
    }
}

fn failed_all(work: &SessionWork) -> Vec<DrillSave> {
    work.phrases
        .iter()
        .map(|phrase| DrillSave {
            phrase: phrase.clone(),
            content: None,
        })
        .collect()
}
