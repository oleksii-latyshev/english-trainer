use super::build_prompt::BuildPrompt;
use super::material::PhraseMaterial;
use crate::learning::ReviewResponse;
use crate::mistakes::domain::practice::InputKind;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const MAX_EARLIER: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EarlierPick {
    pub card_id: u64,
    pub source_day: String,
    pub source_position: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EarlierResult {
    pub answer: Option<String>,
    pub used: bool,
    pub counted: bool,
    #[serde(skip)]
    #[ts(skip)]
    pub input: Option<InputKind>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EarlierEntry {
    pub position: u32,
    pub card_id: u64,
    pub source_day: String,
    pub source_position: u32,
    pub material: PhraseMaterial,
    pub prompt: BuildPrompt,
    pub result: Option<EarlierResult>,
}

pub fn result_of(
    material: &PhraseMaterial,
    answer: Option<&str>,
    input: InputKind,
) -> EarlierResult {
    let answer = answer.map(str::trim).filter(|text| !text.is_empty());
    EarlierResult {
        used: answer.is_some_and(|text| material.uses_a_form(text)),
        counted: answer.is_some() && input == InputKind::Spoken,
        answer: answer.map(str::to_string),
        input: answer.map(|_| input),
    }
}

pub fn review_of(result: &EarlierResult) -> Option<ReviewResponse> {
    result.counted.then_some(if result.used {
        ReviewResponse::Remembered
    } else {
        ReviewResponse::NeedPractice
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct EarlierPhraseView {
    pub position: u32,
    pub phrase: String,
    pub forms: Vec<String>,
    pub prompt: BuildPrompt,
    pub sentence: String,
    pub result: Option<EarlierResult>,
}

pub fn earlier_view_of(entries: &[EarlierEntry]) -> Vec<EarlierPhraseView> {
    entries
        .iter()
        .map(|entry| EarlierPhraseView {
            position: entry.position,
            phrase: entry.material.phrase.clone(),
            forms: entry.material.forms.clone(),
            prompt: entry.prompt.clone(),
            sentence: entry.material.build_sentence.clone(),
            result: entry.result.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::daily_phrases::domain::bank::bank_material;

    fn keep_track() -> PhraseMaterial {
        bank_material(0).unwrap()
    }

    #[test]
    fn a_spoken_answer_with_a_form_of_the_phrase_is_remembered() {
        let result = result_of(
            &keep_track(),
            Some("We kept track of every bug."),
            InputKind::Spoken,
        );
        assert!(result.used && result.counted);
        assert_eq!(review_of(&result), Some(ReviewResponse::Remembered));
    }

    #[test]
    fn a_spoken_answer_without_the_phrase_needs_practice() {
        let result = result_of(&keep_track(), Some("We wrote it down."), InputKind::Spoken);
        assert!(!result.used && result.counted);
        assert_eq!(review_of(&result), Some(ReviewResponse::NeedPractice));
    }

    #[test]
    fn typed_answers_and_show_me_leave_the_card_due() {
        let typed = result_of(&keep_track(), Some("I keep track of it."), InputKind::Typed);
        assert!(typed.used && !typed.counted);
        assert_eq!(review_of(&typed), None);
        let shown = result_of(&keep_track(), None, InputKind::Spoken);
        assert_eq!(shown.answer, None);
        assert_eq!(review_of(&shown), None);
    }
}
