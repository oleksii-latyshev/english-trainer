use super::build_prompt::BuildPrompt;
use super::earlier::{earlier_view_of, EarlierEntry, EarlierPhraseView};
use super::material::PhraseMaterial;
use crate::mistakes::domain::answer::same_sentence;
use crate::mistakes::domain::practice::InputKind;
use crate::mistakes::domain::words::tokens;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const MAX_USE_TRIES: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum PhraseStage {
    Meet,
    Build,
    Fill,
    Use,
}

pub const STAGES: [PhraseStage; 4] = [
    PhraseStage::Meet,
    PhraseStage::Build,
    PhraseStage::Fill,
    PhraseStage::Use,
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StageResult {
    pub passed: bool,
    pub answer: Option<String>,
    #[serde(skip)]
    #[ts(skip)]
    pub input: Option<InputKind>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UseResult {
    pub answer: Option<String>,
    pub used: bool,
    pub tries: u32,
    pub done: bool,
    #[serde(skip)]
    #[ts(skip)]
    pub input: Option<InputKind>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhraseEntry {
    pub position: u32,
    pub material: PhraseMaterial,
    pub card_id: Option<u64>,
    pub build_prompt: BuildPrompt,
    pub met: bool,
    pub build: Option<StageResult>,
    pub fill: Option<StageResult>,
    pub use_result: UseResult,
}

impl PhraseEntry {
    pub fn new(position: u32, material: PhraseMaterial, card_id: Option<u64>) -> Self {
        Self {
            position,
            build_prompt: BuildPrompt::meaning_of(&material),
            material,
            card_id,
            met: false,
            build: None,
            fill: None,
            use_result: UseResult::default(),
        }
    }

    pub fn is_done(&self, stage: PhraseStage) -> bool {
        match stage {
            PhraseStage::Meet => self.met,
            PhraseStage::Build => self.build.is_some(),
            PhraseStage::Fill => self.fill.is_some(),
            PhraseStage::Use => self.use_result.done,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct NextPhraseStep {
    pub position: u32,
    pub stage: PhraseStage,
}

pub fn next_step(entries: &[PhraseEntry]) -> Option<NextPhraseStep> {
    STAGES.into_iter().find_map(|stage| {
        entries
            .iter()
            .find(|entry| !entry.is_done(stage))
            .map(|entry| NextPhraseStep {
                position: entry.position,
                stage,
            })
    })
}

pub fn build_passes(material: &PhraseMaterial, answer: Option<&str>) -> bool {
    answer.is_some_and(|text| {
        let answer = tokens(text);
        material
            .accepted_builds()
            .iter()
            .any(|version| tokens(version) == answer)
    })
}

pub fn fill_passes(material: &PhraseMaterial, answer: Option<&str>) -> bool {
    answer.is_some_and(|text| {
        material
            .forms
            .iter()
            .any(|form| same_sentence(text.trim(), form))
    })
}

pub fn apply_answer(
    entry: &mut PhraseEntry,
    stage: PhraseStage,
    answer: Option<&str>,
    input: InputKind,
) {
    let answer = answer.map(str::trim).filter(|text| !text.is_empty());
    match stage {
        PhraseStage::Meet => entry.met = true,
        PhraseStage::Build => {
            entry.build = Some(StageResult {
                passed: build_passes(&entry.material, answer),
                answer: answer.map(str::to_string),
                input: answer.map(|_| input),
            });
        }
        PhraseStage::Fill => {
            entry.fill = Some(StageResult {
                passed: fill_passes(&entry.material, answer),
                answer: answer.map(str::to_string),
                input: answer.map(|_| input),
            });
        }
        PhraseStage::Use => {
            let result = &mut entry.use_result;
            match answer {
                Some(text) => {
                    result.used = entry.material.uses_a_form(text);
                    result.answer = Some(text.to_string());
                    result.input = Some(input);
                    result.tries += 1;
                    result.done = result.used || result.tries >= MAX_USE_TRIES;
                }
                None => result.done = true,
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PhraseCardView {
    pub position: u32,
    pub material: PhraseMaterial,
    pub build_prompt: BuildPrompt,
    pub met: bool,
    pub build: Option<StageResult>,
    pub fill: Option<StageResult>,
    pub use_result: UseResult,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DailyPhrasesView {
    pub earlier: Vec<EarlierPhraseView>,
    pub entries: Vec<PhraseCardView>,
    pub next: Option<NextPhraseStep>,
}

pub fn view_of(entries: &[PhraseEntry], earlier: &[EarlierEntry]) -> DailyPhrasesView {
    DailyPhrasesView {
        earlier: earlier_view_of(earlier),
        entries: entries
            .iter()
            .map(|entry| PhraseCardView {
                position: entry.position,
                material: entry.material.clone(),
                build_prompt: entry.build_prompt.clone(),
                met: entry.met,
                build: entry.build.clone(),
                fill: entry.fill.clone(),
                use_result: entry.use_result.clone(),
            })
            .collect(),
        next: next_step(entries),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TodayPhrase {
    pub phrase: String,
    pub forms: Vec<String>,
    pub meaning: String,
    pub when: Option<String>,
    pub example: Option<String>,
    pub source: super::material::PhraseSource,
    pub use_answer: Option<String>,
    pub used: bool,
}

pub fn today_of(entries: &[PhraseEntry]) -> Vec<TodayPhrase> {
    entries
        .iter()
        .map(|entry| TodayPhrase {
            phrase: entry.material.phrase.clone(),
            forms: entry.material.forms.clone(),
            meaning: entry.material.meaning.clone(),
            when: entry.material.when.clone(),
            example: entry.material.examples.first().cloned(),
            source: entry.material.source,
            use_answer: entry.use_result.answer.clone(),
            used: entry.use_result.used,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::daily_phrases::domain::bank::bank_material;

    fn entry(position: u32, index: usize) -> PhraseEntry {
        PhraseEntry::new(position, bank_material(index).unwrap(), None)
    }

    fn keep_track() -> PhraseEntry {
        entry(0, 0)
    }

    #[test]
    fn the_order_is_every_phrase_through_one_stage_before_the_next_stage() {
        let mut entries = vec![entry(0, 0), entry(1, 1)];
        let mut seen = Vec::new();
        while let Some(step) = next_step(&entries) {
            seen.push((step.position, step.stage));
            let target = entries
                .iter_mut()
                .find(|entry| entry.position == step.position)
                .unwrap();
            apply_answer(target, step.stage, Some("x x"), InputKind::Typed);
            if step.stage == PhraseStage::Use {
                target.use_result.done = true;
            }
        }
        use PhraseStage::{Build, Fill, Meet, Use};
        assert_eq!(
            seen,
            [
                (0, Meet),
                (1, Meet),
                (0, Build),
                (1, Build),
                (0, Fill),
                (1, Fill),
                (0, Use),
                (1, Use)
            ]
        );
    }

    #[test]
    fn nothing_is_next_for_an_empty_or_finished_set() {
        assert_eq!(next_step(&[]), None);
        let mut done = keep_track();
        done.met = true;
        done.build = Some(StageResult {
            passed: true,
            answer: None,
            input: None,
        });
        done.fill = done.build.clone();
        done.use_result.done = true;
        assert_eq!(next_step(&[done]), None);
    }

    #[test]
    fn meeting_a_phrase_marks_it_met() {
        let mut entry = keep_track();
        apply_answer(&mut entry, PhraseStage::Meet, None, InputKind::Typed);
        assert!(entry.met);
    }

    #[test]
    fn build_passes_when_the_words_in_order_make_the_sentence_ignoring_case_and_punctuation() {
        let entry = keep_track();
        assert_eq!(
            entry.material.build_sentence,
            "We keep track of every bug in one shared board."
        );
        assert!(build_passes(
            &entry.material,
            Some("we keep track of every bug in one shared board")
        ));
        assert!(!build_passes(
            &entry.material,
            Some("keep we track of every bug in one shared board")
        ));
        assert!(!build_passes(&entry.material, None));
    }

    #[test]
    fn build_passes_in_any_accepted_order_and_misses_with_a_distractor() {
        let mut entry = keep_track();
        entry.material.build_accepted = vec![
            entry.material.build_sentence.clone(),
            "In one shared board we keep track of every bug.".into(),
        ];
        entry.material.build_distractors = vec!["on".into()];
        assert!(build_passes(
            &entry.material,
            Some("In one shared board we keep track of every bug")
        ));
        assert!(!build_passes(
            &entry.material,
            Some("We keep track on every bug in one shared board")
        ));
    }

    #[test]
    fn show_me_on_build_and_fill_is_a_result_that_did_not_pass() {
        let mut entry = keep_track();
        apply_answer(&mut entry, PhraseStage::Build, None, InputKind::Typed);
        apply_answer(&mut entry, PhraseStage::Fill, None, InputKind::Typed);
        let build = entry.build.unwrap();
        assert!(!build.passed);
        assert_eq!(build.answer, None);
        assert!(!entry.fill.unwrap().passed);
    }

    #[test]
    fn fill_passes_for_any_form_ignoring_case_and_punctuation() {
        let entry = keep_track();
        assert!(fill_passes(&entry.material, Some("Keep track of")));
        assert!(fill_passes(&entry.material, Some("kept track of.")));
        assert!(!fill_passes(&entry.material, Some("keep tracks of")));
        assert!(!fill_passes(&entry.material, None));
    }

    #[test]
    fn using_the_phrase_finishes_the_step_on_the_first_try() {
        let mut entry = keep_track();
        apply_answer(
            &mut entry,
            PhraseStage::Use,
            Some("I keep track of everything in a notebook."),
            InputKind::Typed,
        );
        let result = &entry.use_result;
        assert!(result.used && result.done);
        assert_eq!(result.tries, 1);
    }

    #[test]
    fn a_miss_allows_one_more_try_and_then_the_step_is_done() {
        let mut entry = keep_track();
        apply_answer(
            &mut entry,
            PhraseStage::Use,
            Some("I write everything down."),
            InputKind::Typed,
        );
        assert!(!entry.use_result.done);
        apply_answer(
            &mut entry,
            PhraseStage::Use,
            Some("I use a notebook."),
            InputKind::Spoken,
        );
        let result = &entry.use_result;
        assert!(result.done && !result.used);
        assert_eq!(result.tries, 2);
        assert_eq!(result.answer.as_deref(), Some("I use a notebook."));
    }

    #[test]
    fn moving_on_finishes_the_step_and_keeps_the_last_try() {
        let mut entry = keep_track();
        apply_answer(
            &mut entry,
            PhraseStage::Use,
            Some("Notes."),
            InputKind::Typed,
        );
        apply_answer(&mut entry, PhraseStage::Use, None, InputKind::Typed);
        assert!(entry.use_result.done);
        assert_eq!(entry.use_result.answer.as_deref(), Some("Notes."));
        assert_eq!(entry.use_result.tries, 1);
    }

    #[test]
    fn the_view_lists_every_entry_with_its_results_and_the_next_step() {
        let mut first = entry(0, 0);
        first.met = true;
        let view = view_of(&[first, entry(1, 1)], &[]);
        assert_eq!(view.entries.len(), 2);
        assert!(view.entries[0].met);
        assert_eq!(
            view.next,
            Some(NextPhraseStep {
                position: 1,
                stage: PhraseStage::Meet
            })
        );
    }

    #[test]
    fn today_lists_the_phrases_with_their_use_answers() {
        let mut entry = keep_track();
        apply_answer(
            &mut entry,
            PhraseStage::Use,
            Some("I keep track of tasks."),
            InputKind::Typed,
        );
        let today = today_of(&[entry]);
        assert_eq!(today[0].phrase, "keep track of");
        assert!(today[0].used);
        assert_eq!(
            today[0].use_answer.as_deref(),
            Some("I keep track of tasks.")
        );
    }
}
