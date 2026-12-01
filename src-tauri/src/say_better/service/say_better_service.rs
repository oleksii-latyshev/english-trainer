use crate::say_better::domain::rehearsal::{
    card_of as rehearsal_card_of, is_known_pass, pick_for_session, pick_recent, LAST_PASS,
    RECENT_DAYS,
};
use crate::say_better::domain::schedule::{day_start_ms, local_day, DAY_MS};
use crate::say_better::domain::selection::{due_count, is_pass, pick, Candidate};
use crate::say_better::domain::view::{
    RehearsalResult, RehearsalRun, SayBetterCard, SayBetterOverview, SayBetterResult, SayBetterRun,
};
use crate::say_better::error::SayBetterError;
use crate::say_better::ports::{Clock, ReviewStore};
use std::sync::Arc;

const MAX_ANSWER_CHARS: usize = 4_000;

#[derive(Clone)]
pub struct SayBetterService {
    store: Arc<dyn ReviewStore>,
    clock: Arc<dyn Clock>,
}

struct Today {
    day: i64,
    starts_at_ms: i64,
}

impl SayBetterService {
    pub fn new(store: Arc<dyn ReviewStore>, clock: Arc<dyn Clock>) -> Self {
        Self { store, clock }
    }

    fn today(&self) -> Result<Today, SayBetterError> {
        let now_ms = self.clock.now_ms();
        let offset_ms = self.store.utc_offset_ms(now_ms)?;
        let day = local_day(now_ms, offset_ms);
        Ok(Today {
            day,
            starts_at_ms: day_start_ms(day, offset_ms),
        })
    }

    pub fn overview(&self) -> Result<SayBetterOverview, SayBetterError> {
        let today = self.today()?;
        let candidates = self.store.candidates(today.starts_at_ms)?;
        Ok(SayBetterOverview {
            due_count: u32::try_from(due_count(&candidates, today.day)).unwrap_or(u32::MAX),
        })
    }

    pub fn start(&self) -> Result<SayBetterRun, SayBetterError> {
        let today = self.today()?;
        let cards: Vec<SayBetterCard> = pick(self.store.candidates(today.starts_at_ms)?, today.day)
            .into_iter()
            .map(card_of)
            .collect();
        if cards.is_empty() {
            return Err(SayBetterError::NothingToPractice);
        }
        Ok(SayBetterRun { cards })
    }

    pub fn answer(
        &self,
        session_id: u64,
        sequence: usize,
        transcript: &str,
    ) -> Result<SayBetterResult, SayBetterError> {
        let transcript = transcript.trim();
        if transcript.is_empty() || transcript.chars().count() > MAX_ANSWER_CHARS {
            return Err(SayBetterError::InvalidAnswer);
        }
        let today = self.today()?;
        let candidate = self
            .store
            .candidate(session_id, sequence, today.starts_at_ms)?
            .filter(|candidate| candidate.is_due(today.day))
            .ok_or(SayBetterError::NotDue)?;
        let comparison = candidate.compare(transcript);
        let passed = is_pass(&comparison);
        let review = candidate.review(today.day).after(passed, today.day);
        self.store.save(session_id, sequence, &review)?;
        Ok(SayBetterResult {
            passed,
            left_queue: review.is_done,
            comes_back_in_days: (!review.is_done)
                .then(|| u32::try_from((review.due_day - today.day).max(1)).unwrap_or(u32::MAX)),
            comparison,
        })
    }

    pub fn start_rehearsal(&self, session_id: Option<u64>) -> Result<RehearsalRun, SayBetterError> {
        let picked = match session_id {
            Some(session_id) => pick_for_session(self.store.session_candidates(session_id)?),
            None => {
                let today = self.today()?;
                let since_ms = today.starts_at_ms - RECENT_DAYS * DAY_MS;
                pick_recent(self.store.candidates_since(since_ms)?, today.day)
            }
        };
        Ok(RehearsalRun {
            cards: picked.into_iter().map(rehearsal_card_of).collect(),
        })
    }

    pub fn answer_rehearsal(
        &self,
        session_id: u64,
        sequence: usize,
        pass: u8,
        transcript: &str,
        peeked: bool,
    ) -> Result<RehearsalResult, SayBetterError> {
        if !is_known_pass(pass) {
            return Err(SayBetterError::UnknownPass);
        }
        let transcript = transcript.trim();
        if transcript.is_empty() || transcript.chars().count() > MAX_ANSWER_CHARS {
            return Err(SayBetterError::InvalidAnswer);
        }
        let candidate = self
            .store
            .any_candidate(session_id, sequence)?
            .filter(Candidate::is_checkable)
            .ok_or(SayBetterError::NotRehearsable)?;
        let comparison = candidate.compare(transcript);
        let passed = is_pass(&comparison);
        let counts_as_recall = pass == LAST_PASS && !peeked && passed;
        let comes_back_in_days = if counts_as_recall {
            let today = self.today()?;
            let review = if candidate.is_due(today.day) {
                let advanced = candidate.review(today.day).after(true, today.day);
                self.store.save(session_id, sequence, &advanced)?;
                advanced
            } else {
                candidate.review(today.day)
            };
            (!review.is_done)
                .then(|| u32::try_from((review.due_day - today.day).max(1)).unwrap_or(u32::MAX))
        } else {
            None
        };
        Ok(RehearsalResult {
            passed,
            comes_back_in_days,
            comparison,
        })
    }
}

fn card_of(candidate: Candidate) -> SayBetterCard {
    SayBetterCard {
        session_id: candidate.session_id,
        sequence: u32::try_from(candidate.sequence).unwrap_or(u32::MAX),
        question: candidate.question,
        said: candidate.said,
    }
}
