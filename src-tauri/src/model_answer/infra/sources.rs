use crate::daily_phrases::DailyPhrasesService;
use crate::model_answer::{domain::AnswerPhrase, error::ModelAnswerError, ports::PhraseSource};

pub struct DailyPhraseSource {
    daily_phrases: DailyPhrasesService,
}

impl DailyPhraseSource {
    pub fn new(daily_phrases: DailyPhrasesService) -> Self {
        Self { daily_phrases }
    }
}

impl PhraseSource for DailyPhraseSource {
    fn phrases(&self) -> Result<Vec<AnswerPhrase>, ModelAnswerError> {
        let today = self
            .daily_phrases
            .today()
            .map_err(|error| ModelAnswerError::Phrases(error.to_string()))?;
        Ok(today
            .into_iter()
            .map(|entry| AnswerPhrase {
                phrase: entry.phrase,
                forms: entry.forms,
            })
            .collect())
    }
}
