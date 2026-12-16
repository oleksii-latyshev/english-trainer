use crate::conversation::SessionStore;
use crate::phrase_drill::error::PhraseDrillError;
use crate::phrase_drill::ports::PhraseTranslator;
use crate::translation::{validate_request, TranslationRequest, TranslationService};

#[derive(Clone)]
pub struct NativePhraseTranslator {
    sessions: SessionStore,
    translation: TranslationService,
}

impl NativePhraseTranslator {
    pub fn new(sessions: SessionStore, translation: TranslationService) -> Self {
        Self {
            sessions,
            translation,
        }
    }
}

impl PhraseTranslator for NativePhraseTranslator {
    fn native_language(&self) -> Result<String, PhraseDrillError> {
        self.sessions
            .translation_settings()
            .map(|settings| settings.native_language)
            .map_err(PhraseDrillError::Translation)
    }

    fn translate(
        &self,
        phrase: &str,
        context: &str,
        native_language: &str,
    ) -> Result<String, PhraseDrillError> {
        let mut request = TranslationRequest {
            text: phrase.to_string(),
            context: context.to_string(),
        };
        validate_request(&mut request).map_err(PhraseDrillError::Translation)?;
        self.translation
            .translate(&request, native_language)
            .map(|answer| answer.translation)
            .map_err(PhraseDrillError::Translation)
    }
}
