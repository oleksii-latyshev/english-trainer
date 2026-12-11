use crate::daily_phrases::error::DailyPhrasesError;
use crate::daily_phrases::ports::PhraseBook;
use crate::learning::LearningService;

pub struct LearningPhraseBook {
    learning: LearningService,
}

impl LearningPhraseBook {
    pub fn new(learning: LearningService) -> Self {
        Self { learning }
    }
}

impl PhraseBook for LearningPhraseBook {
    fn save(&self, phrase: &str, meaning: &str) -> Result<u64, DailyPhrasesError> {
        self.learning
            .save_phrase(phrase, meaning, None, None)
            .map(|card| card.id)
            .map_err(DailyPhrasesError::Memory)
    }
}
