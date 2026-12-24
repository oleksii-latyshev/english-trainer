use crate::conversation::SessionStore;
use crate::daily_phrases::error::DailyPhrasesError;
use crate::daily_phrases::ports::BuildTranslator;
use crate::translation::{TranslationRequest, TranslationService};

#[derive(Clone)]
pub struct NativeBuildTranslator {
    sessions: SessionStore,
    translation: TranslationService,
}

impl NativeBuildTranslator {
    pub fn new(sessions: SessionStore, translation: TranslationService) -> Self {
        Self {
            sessions,
            translation,
        }
    }
}

impl BuildTranslator for NativeBuildTranslator {
    fn native_language(&self) -> Result<String, DailyPhrasesError> {
        self.sessions
            .translation_settings()
            .map(|settings| settings.native_language)
            .map_err(DailyPhrasesError::Translation)
    }

    fn translate(
        &self,
        sentence: &str,
        native_language: &str,
    ) -> Result<String, DailyPhrasesError> {
        let request = TranslationRequest {
            text: sentence.to_string(),
            context: String::new(),
        };
        self.translation
            .translate(&request, native_language)
            .map(|answer| answer.translation)
            .map_err(DailyPhrasesError::Translation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::test_memory::TestMemory;
    use crate::translation::{
        ClaudeTranslator, CloudTranslation, GeminiTranslator, SessionTranslationCache,
    };

    #[test]
    fn a_cached_sentence_is_answered_from_the_cache_without_asking_gemini_or_claude() {
        let memory = TestMemory::open();
        let sentence = "I need to sort out this bug before the release.";
        memory
            .sessions
            .store_translation(
                &sentence.to_lowercase(),
                "ru",
                "Мне нужно разобраться с этой ошибкой до релиза.",
                1,
            )
            .unwrap();
        let translation = TranslationService::new(None).with_cloud(CloudTranslation::new(
            SessionTranslationCache::new(memory.sessions.clone()),
            GeminiTranslator,
            ClaudeTranslator,
        ));
        let translator = NativeBuildTranslator::new(memory.sessions.clone(), translation);

        assert_eq!(translator.native_language().unwrap(), "ru");
        assert_eq!(
            translator.translate(sentence, "ru").unwrap(),
            "Мне нужно разобраться с этой ошибкой до релиза."
        );
    }
}
