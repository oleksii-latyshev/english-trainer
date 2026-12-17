use crate::learning::{normalize_phrase, CardOrigin, LearningService, LearningStatus};
use crate::word_capture::{domain::SavedWord, error::WordCaptureError, ports::PhraseBook};

pub struct LearningPhraseBook {
    learning: LearningService,
}

impl LearningPhraseBook {
    pub fn new(learning: LearningService) -> Self {
        Self { learning }
    }
}

impl PhraseBook for LearningPhraseBook {
    fn save(&self, phrase: &str, meaning: &str) -> Result<SavedWord, WordCaptureError> {
        let normalized = normalize_phrase(phrase);
        let already_saved = self.learning.memory()?.phrase_cards.iter().any(|card| {
            card.normalized_phrase == normalized && card.status != LearningStatus::Archived
        });
        let card = self
            .learning
            .save_phrase(phrase, meaning, None, None, CardOrigin::OtherApp)?;
        Ok(SavedWord {
            card,
            already_saved,
        })
    }
}
