use super::{SessionStore, State};
use crate::conversation::domain::rules::MAX_SAFE_SESSION_ID;
use crate::conversation::domain::{CoachingFailure, TurnCoaching};
use crate::conversation::error::ConversationError;
use crate::persistence::CoachingProgress;
use crate::providers::TurnFeedback;
use std::sync::Mutex;
use std::time::Instant;

#[derive(Default)]
pub(crate) struct CoachingStatus {
    resume_at: Mutex<Option<Instant>>,
}

impl CoachingStatus {
    fn resume_at(&self) -> Option<Instant> {
        *self.resume_at.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub(crate) fn is_paused(&self) -> bool {
        self.resume_at().is_some_and(|at| Instant::now() < at)
    }

    pub(crate) fn paused_until(&self) -> Option<Instant> {
        self.resume_at().filter(|at| Instant::now() < *at)
    }

    pub(crate) fn pause_until(&self, at: Instant) {
        *self.resume_at.lock().unwrap_or_else(|p| p.into_inner()) = Some(at);
    }

    pub(crate) fn resume(&self) {
        *self.resume_at.lock().unwrap_or_else(|p| p.into_inner()) = None;
    }
}

impl SessionStore {
    pub(super) fn turn_coaching(
        &self,
        state: &State,
        session_id: u64,
        turn_count: usize,
    ) -> Result<Vec<TurnCoaching>, ConversationError> {
        let progress = state.database.coaching_progress(session_id, turn_count)?;
        let mut reviewed: std::collections::HashMap<usize, TurnFeedback> = state
            .database
            .reviewed_answers(session_id)?
            .into_iter()
            .map(|answer| (answer.sequence, answer.feedback))
            .collect();
        let is_paused = self.coaching.is_paused();
        let mut coaching = Vec::with_capacity(turn_count);
        for (index, progress) in progress.into_iter().enumerate() {
            coaching.push(match (progress, reviewed.remove(&(index + 1))) {
                (_, Some(feedback)) => TurnCoaching::Ready { feedback },
                (CoachingProgress::GaveUp(reason), None) => TurnCoaching::Failed { reason },
                (_, None) if is_paused => TurnCoaching::Paused,
                _ => TurnCoaching::Pending,
            });
        }
        Ok(coaching)
    }

    pub(super) fn waiting_coaching(
        &self,
        state: &State,
        session_id: u64,
        turn_count: usize,
    ) -> Result<usize, ConversationError> {
        Ok(state
            .database
            .coaching_progress(session_id, turn_count)?
            .into_iter()
            .filter(|progress| *progress == CoachingProgress::Waiting)
            .count())
    }

    #[cfg(test)]
    pub fn is_coaching_paused(&self) -> bool {
        self.coaching.is_paused()
    }

    pub fn retry_answer_coaching(
        &self,
        session_id: u64,
        sequence: usize,
    ) -> Result<bool, ConversationError> {
        if session_id > MAX_SAFE_SESSION_ID || sequence == 0 {
            return Err(ConversationError::AnswerNotFound);
        }
        let mut state = self.lock();
        let needs_feedback = state
            .database
            .reset_coaching_failures(session_id, sequence)?;
        self.coaching.resume();
        Ok(needs_feedback)
    }

    pub(crate) fn coaching_queue(
        &self,
        session_id: u64,
    ) -> Result<Vec<crate::persistence::UncoachedAnswer>, ConversationError> {
        self.lock()
            .database
            .coaching_queue(session_id)
            .map_err(ConversationError::from)
    }

    pub(crate) fn record_coaching_failures(
        &self,
        session_id: u64,
        sequences: &[usize],
        failure: CoachingFailure,
    ) -> Result<(), ConversationError> {
        let mut state = self.lock();
        for sequence in sequences {
            state
                .database
                .record_coaching_failure(session_id, *sequence, failure)?;
        }
        Ok(())
    }

    pub(crate) fn active_session_id(&self) -> Option<u64> {
        self.lock().active.as_ref().map(|active| active.id)
    }

    pub(crate) fn coaching_status(&self) -> std::sync::Arc<CoachingStatus> {
        self.coaching.clone()
    }
}
