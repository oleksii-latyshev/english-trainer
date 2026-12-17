use super::material::PhraseMaterial;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

const MAX_SENTENCE_CHARS: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BuildPrompt {
    pub text: String,
    pub native_language: Option<String>,
}

impl BuildPrompt {
    pub fn meaning_of(material: &PhraseMaterial) -> Self {
        Self {
            text: material.meaning.clone(),
            native_language: None,
        }
    }

    pub fn native(native_language: &str, text: String) -> Self {
        Self {
            text,
            native_language: Some(native_language.to_string()),
        }
    }

    pub fn is_native(&self, native_language: &str) -> bool {
        self.native_language.as_deref() == Some(native_language)
    }
}

pub fn translatable_sentence(material: &PhraseMaterial) -> Option<&str> {
    let sentence = material.build_sentence.trim();
    (!sentence.is_empty() && sentence.chars().count() <= MAX_SENTENCE_CHARS).then_some(sentence)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::daily_phrases::domain::bank::bank_material;

    #[test]
    fn the_fallback_is_the_english_meaning_without_a_language() {
        let material = bank_material(0).unwrap();
        let prompt = BuildPrompt::meaning_of(&material);
        assert_eq!(prompt.text, material.meaning);
        assert_eq!(prompt.native_language, None);
        assert!(!prompt.is_native("ru"));
    }

    #[test]
    fn an_empty_or_overlong_build_sentence_is_not_sent_for_translation() {
        let mut material = bank_material(0).unwrap();
        assert!(translatable_sentence(&material).is_some());
        material.build_sentence = "   ".to_string();
        assert_eq!(translatable_sentence(&material), None);
        material.build_sentence = "word ".repeat(30);
        assert_eq!(translatable_sentence(&material), None);
    }
}
