use crate::daily_phrases::error::DailyPhrasesError;
use crate::daily_phrases::ports::PhraseBook;
use crate::learning::{CardOrigin, LearningService, ReviewResponse};

pub struct LearningPhraseBook {
    learning: LearningService,
}

impl LearningPhraseBook {
    pub fn new(learning: LearningService) -> Self {
        Self { learning }
    }
}

impl PhraseBook for LearningPhraseBook {
    fn save(&self, phrase: &str, meaning: &str, day: &str) -> Result<u64, DailyPhrasesError> {
        let origin = CardOrigin::PhraseOfTheDay {
            day: day.to_string(),
        };
        self.learning
            .save_phrase(phrase, meaning, None, None, origin)
            .map(|card| card.id)
            .map_err(DailyPhrasesError::Memory)
    }

    fn review(&self, card_id: u64, response: ReviewResponse) -> Result<(), DailyPhrasesError> {
        self.learning
            .review_phrase(card_id, response)
            .map_err(DailyPhrasesError::Memory)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::{test_memory::TestMemory, PhraseOrigin};

    #[test]
    fn a_phrase_of_the_day_is_saved_with_its_lesson_day() {
        let memory = TestMemory::open();
        LearningPhraseBook::new(memory.learning.clone())
            .save(
                "keep track of",
                "Follow how something changes.",
                "2026-12-16",
            )
            .unwrap();
        let origins = memory.origins("keep track of");
        assert_eq!(origins.len(), 1);
        assert_eq!(origins[0].origin, PhraseOrigin::PhraseOfTheDay);
        assert_eq!(origins[0].lesson_day.as_deref(), Some("2026-12-16"));
    }

    #[test]
    fn a_review_answer_moves_the_card_through_the_memory_schedule() {
        let memory = TestMemory::open();
        let book = LearningPhraseBook::new(memory.learning.clone());
        let card_id = book
            .save(
                "keep track of",
                "Follow how something changes.",
                "2026-12-16",
            )
            .unwrap();
        book.review(card_id, ReviewResponse::Remembered).unwrap();
        let card = memory.learning.memory().unwrap().phrase_cards.remove(0);
        assert_eq!(card.interval_days, 2);
        assert!(card.last_reviewed_at.is_some());
        assert!(!card.is_due);
    }

    #[test]
    fn a_word_taken_in_a_debrief_and_taught_later_keeps_one_card_with_both_origins() {
        let memory = TestMemory::open();
        memory
            .learning
            .save_phrase("keep track of", "", None, None, CardOrigin::Debrief)
            .unwrap();
        let card_id = LearningPhraseBook::new(memory.learning.clone())
            .save(
                "keep track of",
                "Follow how something changes.",
                "2026-12-16",
            )
            .unwrap();
        let cards = memory.learning.memory().unwrap().phrase_cards;
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].id, card_id);
        let origins: Vec<_> = cards[0]
            .origins
            .iter()
            .map(|origin| origin.origin)
            .collect();
        assert_eq!(origins.len(), 2);
        assert!(origins.contains(&PhraseOrigin::Debrief));
        assert!(origins.contains(&PhraseOrigin::PhraseOfTheDay));
    }
}
