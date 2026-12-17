use crate::check_in::{
    error::CheckInError,
    ports::{FocusSource, PhraseMemory},
    widget::{DueMemory, DuePhrase},
    FocusCard,
};
use crate::conversation::SessionStore;
use crate::learning::{CardOrigin, LearningService};

pub struct LearningMemory {
    learning: LearningService,
}

impl LearningMemory {
    pub fn new(learning: LearningService) -> Self {
        Self { learning }
    }
}

impl PhraseMemory for LearningMemory {
    fn remember(&self, phrase: &str, meaning: &str) -> Result<(), CheckInError> {
        self.learning
            .save_phrase(phrase, meaning, None, None, CardOrigin::CheckIn)
            .map(|_| ())
            .map_err(CheckInError::storage("save the phrase for"))
    }

    fn due(&self) -> Result<DueMemory, CheckInError> {
        let memory = self
            .learning
            .memory()
            .map_err(CheckInError::storage("read what is due for"))?;
        let mut cards: Vec<_> = memory
            .phrase_cards
            .into_iter()
            .filter(|card| card.is_due)
            .collect();
        cards.sort_by_key(|card| card.next_review_at);
        Ok(DueMemory {
            phrases: cards
                .into_iter()
                .map(|card| DuePhrase {
                    phrase: card.phrase,
                    meaning: card.meaning_or_note,
                })
                .collect(),
            count: memory.due_count,
        })
    }
}

pub struct SessionFocus {
    sessions: SessionStore,
}

impl SessionFocus {
    pub fn new(sessions: SessionStore) -> Self {
        Self { sessions }
    }
}

impl FocusSource for SessionFocus {
    fn current_focus(&self) -> Result<Option<FocusCard>, CheckInError> {
        self.sessions
            .with_database(|database, _| database.current_rule_target())
            .map(|target| {
                target.map(|target| FocusCard {
                    title: target.cue,
                    summary: target.target,
                })
            })
            .map_err(CheckInError::storage("read the focus rule for"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::{test_memory::TestMemory, PhraseOrigin};

    #[test]
    fn a_check_in_sentence_is_saved_with_the_check_in_origin() {
        let memory = TestMemory::open();
        LearningMemory::new(memory.learning.clone())
            .remember("I have been working on", "A habit that is still going on.")
            .unwrap();
        let origins = memory.origins("I have been working on");
        assert_eq!(origins.len(), 1);
        assert_eq!(origins[0].origin, PhraseOrigin::CheckIn);
        assert_eq!(origins[0].lesson_day, None);
    }
}
