use crate::conversation::SessionStore;
use crate::learning::{error::LearningError, ports::CardTranslator};
use crate::translation::{validate_request, TranslationRequest, TranslationService};

#[derive(Clone)]
pub struct NativeCardTranslator {
    sessions: SessionStore,
    translation: TranslationService,
}

impl NativeCardTranslator {
    pub fn new(sessions: SessionStore, translation: TranslationService) -> Self {
        Self {
            sessions,
            translation,
        }
    }
}

impl CardTranslator for NativeCardTranslator {
    fn native_language(&self) -> Result<String, LearningError> {
        self.sessions
            .translation_settings()
            .map(|settings| settings.native_language)
            .map_err(LearningError::Translation)
    }

    fn translate(
        &self,
        phrase: &str,
        context: &str,
        native_language: &str,
    ) -> Result<Option<String>, LearningError> {
        let mut request = TranslationRequest {
            text: phrase.to_string(),
            context: context.to_string(),
        };
        if validate_request(&mut request).is_err() {
            return Ok(None);
        }
        self.translation
            .translate(&request, native_language)
            .map(|answer| Some(answer.translation))
            .map_err(LearningError::Translation)
    }
}
