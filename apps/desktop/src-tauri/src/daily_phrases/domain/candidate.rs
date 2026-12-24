use super::bank::bank_material;
use super::material::{gap_around, PhraseGap, PhraseMaterial, PhraseSource};
use crate::conversation::domain::TurnCoaching;
use crate::learning::{contains_phrase, normalize_phrase};
use crate::mistakes::domain::answer::same_sentence;
use crate::phrase_drill::DrillContent;
use std::collections::HashSet;

pub const MAX_PHRASES: usize = 5;
pub const MIN_PHRASES: usize = 3;
const MAX_EXAMPLES: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub source: PhraseSource,
    pub phrase: String,
    pub source_note: Option<String>,
    pub said: Option<String>,
    pub better: Option<String>,
    pub meaning: String,
    pub question: Option<String>,
    pub session_id: Option<u64>,
    pub drill: Option<DrillContent>,
}

pub fn drill_source(phrase: &str, coaching: &[TurnCoaching]) -> PhraseSource {
    let overlaps = |text: &str| contains_phrase(text, phrase) || contains_phrase(phrase, text);
    let mut source = PhraseSource::Debrief;
    for state in coaching {
        let TurnCoaching::Ready { feedback } = state else {
            continue;
        };
        if feedback.gaps.iter().any(|gap| overlaps(&gap.word)) {
            return PhraseSource::WordGap;
        }
        if feedback
            .upgrades
            .iter()
            .any(|upgrade| contains_phrase(&upgrade.improved, phrase))
        {
            source = PhraseSource::Upgrade;
        }
    }
    source
}

fn filled(text: Option<&String>) -> Option<String> {
    text.map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn from_drill(candidate: &Candidate, drill: &DrillContent) -> PhraseMaterial {
    let phrase = candidate.phrase.trim().to_string();
    let mut forms = vec![phrase.clone()];
    forms.extend(drill.forms.iter().filter(|form| **form != phrase).cloned());
    let better = filled(candidate.better.as_ref()).or_else(|| filled(drill.better.as_ref()));
    let build = drill.build.clone().filter(|build| {
        better
            .as_ref()
            .is_none_or(|better| !same_sentence(better, &build.sentence))
    });
    let (build_sentence, build_accepted, build_distractors) = build.map_or_else(
        || (String::new(), Vec::new(), Vec::new()),
        |build| (build.sentence, build.accepted, build.distractors),
    );
    PhraseMaterial {
        phrase,
        source: candidate.source,
        source_note: filled(candidate.source_note.as_ref()),
        said: filled(candidate.said.as_ref()),
        better,
        meaning: drill.meaning.clone(),
        when: Some(drill.when.clone()),
        not_when: Some(drill.not_when.clone()),
        pattern: filled(drill.pattern.as_ref()),
        collocations: drill.collocations.clone(),
        examples: drill.examples.iter().take(MAX_EXAMPLES).cloned().collect(),
        forms,
        build_sentence,
        build_words: Vec::new(),
        build_accepted,
        build_distractors,
        gap: PhraseGap {
            before: drill.gap.before.clone(),
            answer: drill.gap.answer.clone(),
            after: drill.gap.after.clone(),
        },
        hint: String::new(),
        question: drill.question.clone(),
        session_id: candidate.session_id,
    }
    .finish()
}

fn from_sentence(candidate: &Candidate) -> Option<PhraseMaterial> {
    let phrase = candidate.phrase.trim().to_string();
    let sentence = filled(candidate.better.as_ref())?;
    let gap = gap_around(&sentence, &phrase)?;
    let meaning = candidate.meaning.trim().to_string();
    let question = filled(candidate.question.as_ref())?;
    if meaning.is_empty() {
        return None;
    }
    Some(
        PhraseMaterial {
            forms: vec![phrase.clone()],
            phrase,
            source: candidate.source,
            source_note: filled(candidate.source_note.as_ref()),
            said: filled(candidate.said.as_ref()),
            better: Some(sentence.clone()),
            meaning,
            when: None,
            not_when: None,
            pattern: None,
            collocations: Vec::new(),
            examples: vec![sentence],
            build_sentence: String::new(),
            build_words: Vec::new(),
            build_accepted: Vec::new(),
            build_distractors: Vec::new(),
            gap,
            hint: String::new(),
            question,
            session_id: candidate.session_id,
        }
        .finish(),
    )
}

pub fn material_of(candidate: &Candidate) -> Option<PhraseMaterial> {
    if normalize_phrase(&candidate.phrase).is_empty() {
        return None;
    }
    match &candidate.drill {
        Some(drill) => Some(from_drill(candidate, drill)),
        None => from_sentence(candidate),
    }
}

pub fn pick(candidates: &[Candidate], taught: &HashSet<String>) -> Vec<PhraseMaterial> {
    let mut ranked: Vec<&Candidate> = candidates.iter().collect();
    ranked.sort_by_key(|candidate| candidate.source);
    let mut seen: HashSet<String> = taught.clone();
    let mut picked: Vec<PhraseMaterial> = Vec::new();
    for candidate in ranked {
        if picked.len() == MAX_PHRASES {
            break;
        }
        let Some(material) = material_of(candidate) else {
            continue;
        };
        if seen.insert(normalize_phrase(&material.phrase)) {
            picked.push(material);
        }
    }
    let mut index = 0;
    while picked.len() < MIN_PHRASES {
        let Some(material) = bank_material(index) else {
            break;
        };
        index += 1;
        if seen.insert(normalize_phrase(&material.phrase)) {
            picked.push(material);
        }
    }
    picked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::daily_phrases::domain::material::display_words;
    use crate::phrase_drill::DrillBuild;
    use crate::providers::{Gap, TurnFeedback, Upgrade};

    fn candidate(source: PhraseSource, phrase: &str) -> Candidate {
        Candidate {
            source,
            phrase: phrase.into(),
            source_note: None,
            said: Some("I did it fast".into()),
            better: Some(format!("We can {phrase} before lunch today.")),
            meaning: "to do it".into(),
            question: Some("What will you do today?".into()),
            session_id: Some(3),
            drill: None,
        }
    }

    fn keys(materials: &[PhraseMaterial]) -> Vec<String> {
        materials
            .iter()
            .map(|material| material.phrase.clone())
            .collect()
    }

    #[test]
    fn candidates_are_taken_in_priority_order() {
        let candidates = [
            candidate(PhraseSource::LinkingWord, "as a result"),
            candidate(PhraseSource::PlainWord, "get ready"),
            candidate(PhraseSource::Calque, "make sense"),
            candidate(PhraseSource::Debrief, "wrap up"),
            candidate(PhraseSource::WordGap, "sort out"),
            candidate(PhraseSource::Upgrade, "move on"),
        ];
        let picked = pick(&candidates, &HashSet::new());
        assert_eq!(
            keys(&picked),
            [
                "sort out",
                "make sense",
                "get ready",
                "as a result",
                "move on"
            ]
        );
    }

    #[test]
    fn at_most_five_are_taken() {
        let candidates: Vec<Candidate> = ["a one", "b two", "c three", "d four", "e five", "f six"]
            .iter()
            .map(|phrase| candidate(PhraseSource::Debrief, phrase))
            .collect();
        assert_eq!(pick(&candidates, &HashSet::new()).len(), MAX_PHRASES);
    }

    #[test]
    fn the_same_phrase_is_taught_once_even_when_spelled_differently() {
        let candidates = [
            candidate(PhraseSource::WordGap, "Sort out"),
            candidate(PhraseSource::Calque, "sort  out!"),
            candidate(PhraseSource::Debrief, "wrap up"),
            candidate(PhraseSource::Debrief, "move on"),
        ];
        let picked = pick(&candidates, &HashSet::new());
        assert_eq!(keys(&picked), ["Sort out", "wrap up", "move on"]);
    }

    #[test]
    fn a_phrase_taught_on_an_earlier_day_is_skipped() {
        let taught: HashSet<String> = ["sort out".to_string()].into();
        let candidates = [
            candidate(PhraseSource::WordGap, "sort out"),
            candidate(PhraseSource::Debrief, "wrap up"),
            candidate(PhraseSource::Debrief, "move on"),
            candidate(PhraseSource::Debrief, "back up"),
        ];
        assert_eq!(
            keys(&pick(&candidates, &taught)),
            ["wrap up", "move on", "back up"]
        );
    }

    #[test]
    fn a_candidate_without_a_buildable_gap_is_dropped() {
        let mut broken = candidate(PhraseSource::WordGap, "sort out");
        broken.better = Some("Nothing useful here.".into());
        let mut no_question = candidate(PhraseSource::Debrief, "wrap up");
        no_question.question = None;
        let picked = pick(&[broken, no_question], &HashSet::new());
        assert!(picked
            .iter()
            .all(|material| material.source == PhraseSource::Topic));
        assert_eq!(picked.len(), MIN_PHRASES);
    }

    #[test]
    fn fewer_than_three_are_topped_up_from_the_bank_without_repeats() {
        let picked = pick(
            &[candidate(PhraseSource::Debrief, "wrap up")],
            &HashSet::new(),
        );
        assert_eq!(picked.len(), MIN_PHRASES);
        assert_eq!(picked[0].source, PhraseSource::Debrief);
        assert!(picked[1..]
            .iter()
            .all(|material| material.source == PhraseSource::Topic));
        let taught: HashSet<String> = picked
            .iter()
            .map(|material| normalize_phrase(&material.phrase))
            .collect();
        let next = pick(&[], &taught);
        assert!(next
            .iter()
            .all(|material| !taught.contains(&normalize_phrase(&material.phrase))));
    }

    #[test]
    fn three_or_more_candidates_do_not_touch_the_bank() {
        let candidates = [
            candidate(PhraseSource::Debrief, "wrap up"),
            candidate(PhraseSource::Debrief, "move on"),
            candidate(PhraseSource::Debrief, "back up"),
        ];
        assert!(pick(&candidates, &HashSet::new())
            .iter()
            .all(|material| material.source == PhraseSource::Debrief));
    }

    #[test]
    fn an_exhausted_bank_leaves_the_set_short() {
        let all: HashSet<String> = (0..)
            .map_while(bank_material)
            .map(|material| normalize_phrase(&material.phrase))
            .collect();
        assert!(pick(&[], &all).is_empty());
    }

    #[test]
    fn a_ready_drill_gives_richer_material_than_the_sentence_fallback() {
        let mut with_drill = candidate(PhraseSource::Calque, "stand out");
        with_drill.drill = Some(crate::phrase_drill::test_content());
        let material = material_of(&with_drill).unwrap();
        assert_eq!(material.forms[0], "stand out");
        assert!(material.forms.len() > 1);
        assert_eq!(material.examples.len(), 2);
        assert!(material.when.is_some());
        assert_eq!(
            material.better.as_deref(),
            Some("We can stand out before lunch today.")
        );
        assert_eq!(
            material.question,
            "What helps a new colleague get noticed quickly?"
        );
        assert_eq!(material.said.as_deref(), Some("I did it fast"));
        assert_eq!(material.session_id, Some(3));
    }

    fn drill_with_build(sentence: &str) -> DrillContent {
        DrillContent {
            build: Some(DrillBuild {
                sentence: sentence.into(),
                accepted: vec![
                    sentence.into(),
                    "Our team made my short demo stand out.".into(),
                ],
                distractors: vec!["up".into()],
            }),
            ..crate::phrase_drill::test_content()
        }
    }

    #[test]
    fn a_build_block_gives_its_own_sentence_and_tiles_with_distractors() {
        let mut with_drill = candidate(PhraseSource::Calque, "stand out");
        with_drill.drill = Some(drill_with_build("My short demo made our team stand out."));
        let material = material_of(&with_drill).unwrap();
        assert_eq!(
            material.build_sentence,
            "My short demo made our team stand out."
        );
        assert!(!material.examples.contains(&material.build_sentence));
        assert_eq!(material.build_accepted.len(), 2);
        assert_eq!(material.build_distractors, ["up"]);
        let mut tiles = material.build_words.clone();
        tiles.sort();
        let mut words = display_words(&material.build_sentence);
        words.push("up".into());
        words.sort();
        assert_eq!(tiles, words);
    }

    #[test]
    fn a_drill_without_a_build_block_falls_back_to_an_example() {
        let mut with_drill = candidate(PhraseSource::Calque, "stand out");
        with_drill.drill = Some(crate::phrase_drill::test_content());
        let material = material_of(&with_drill).unwrap();
        assert!(material.examples.contains(&material.build_sentence));
        assert_eq!(
            material.build_accepted,
            std::slice::from_ref(&material.build_sentence)
        );
        assert!(material.build_distractors.is_empty());
    }

    #[test]
    fn a_build_sentence_that_repeats_the_learners_rewritten_sentence_falls_back() {
        let mut with_drill = candidate(PhraseSource::Calque, "stand out");
        with_drill.drill = Some(drill_with_build("We can stand out before lunch today."));
        let material = material_of(&with_drill).unwrap();
        assert!(material.examples.contains(&material.build_sentence));
        assert!(material.build_distractors.is_empty());
    }

    #[test]
    fn the_sentence_fallback_builds_a_gap_examples_and_a_build_step() {
        let material = material_of(&candidate(PhraseSource::Calque, "sort out")).unwrap();
        assert_eq!(material.examples, ["We can sort out before lunch today."]);
        assert_eq!(material.gap.answer, "sort out");
        assert_eq!(
            material.build_sentence,
            "We can sort out before lunch today."
        );
        assert_eq!(material.build_words.len(), 7);
        assert_ne!(
            material.build_words.join(" "),
            "We can sort out before lunch today"
        );
        assert_eq!(material.hint, "s\u{2026} o\u{2026}");
    }

    fn ready(feedback: TurnFeedback) -> TurnCoaching {
        TurnCoaching::Ready { feedback }
    }

    #[test]
    fn a_drill_is_classified_by_the_coaching_of_its_conversation() {
        let gap = ready(TurnFeedback {
            gaps: vec![Gap {
                original: "very good".into(),
                word: "outstanding".into(),
                meaning: "m".into(),
            }],
            ..TurnFeedback::default()
        });
        let upgrade = ready(TurnFeedback {
            upgrades: vec![Upgrade {
                original: "do the work".into(),
                improved: "get the job done".into(),
                explanation: "e".into(),
            }],
            ..TurnFeedback::default()
        });
        let coaching = [TurnCoaching::Pending, upgrade, gap];
        assert_eq!(
            drill_source("outstanding", &coaching),
            PhraseSource::WordGap
        );
        assert_eq!(
            drill_source("get the job done", &coaching),
            PhraseSource::Upgrade
        );
        assert_eq!(drill_source("get by", &coaching), PhraseSource::Debrief);
    }
}
