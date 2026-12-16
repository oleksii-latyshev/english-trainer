use super::answer::{said_in_order, same_sentence};
use super::answer_context::AnswerContext;
use super::lesson::ContrastLine;
use super::lock_in::{first_difference, LockInItem};
use super::practice::{InputKind, MISS_NOTE};
use super::rules::RuleKey;
use super::spoken_match::said_close_enough;
use super::typed_diff::{typed_diff, DiffWord};
use super::words::{changed_word_indexes, sentence_words};
use serde::Serialize;
use std::collections::BTreeSet;
use ts_rs::TS;

pub const FIXED_NOTE: &str = "You fixed it yourself.";
pub const SHOWN_NOTE: &str = "Here is the version to keep.";

const ARTICLES: [&str; 3] = ["a", "an", "the"];
const PREPOSITIONS: [&str; 26] = [
    "in", "on", "at", "to", "for", "from", "of", "with", "by", "about", "into", "onto", "over",
    "under", "between", "among", "during", "since", "until", "till", "through", "across", "after",
    "before", "against", "without",
];
const TENSE_WORDS: [&str; 17] = [
    "have", "has", "had", "having", "was", "were", "been", "be", "will", "would", "did", "do",
    "does", "am", "is", "are", "being",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum HintKind {
    Tense,
    WordOrder,
    Preposition,
    Article,
    Agreement,
    VerbForm,
    WordForm,
    Collocation,
    WordChoice,
    Grammar,
}

impl HintKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Tense => "Tense",
            Self::WordOrder => "Word order",
            Self::Preposition => "Preposition",
            Self::Article => "Article",
            Self::Agreement => "Agreement",
            Self::VerbForm => "Verb form",
            Self::WordForm => "Word form",
            Self::Collocation => "Collocation",
            Self::WordChoice => "Word choice",
            Self::Grammar => "Grammar",
        }
    }

    pub fn line(self) -> &'static str {
        match self {
            Self::Tense => "Which time does this talk about: finished, or up to now?",
            Self::WordOrder => "Look at the order of the marked words.",
            Self::Preposition => "Check the small linking word.",
            Self::Article => "Does this need a, an, the, or nothing?",
            Self::Agreement => "Does the verb match who or what does it?",
            Self::VerbForm => "Check the form of the verb.",
            Self::WordForm => "Is the marked word in the right form?",
            Self::Collocation => {
                "These words are rarely used together. Think of a natural partner."
            }
            Self::WordChoice => "A different word would fit better here.",
            Self::Grammar => "Something in the marked part does not fit the grammar.",
        }
    }
}

fn kind_of_rule(rule: RuleKey) -> Option<HintKind> {
    match rule {
        RuleKey::PastSimpleVsPresentPerfect
        | RuleKey::PastPerfect
        | RuleKey::PresentSimpleVsContinuous
        | RuleKey::FutureForms
        | RuleKey::Conditionals => Some(HintKind::Tense),
        RuleKey::SubjectVerbAgreement => Some(HintKind::Agreement),
        RuleKey::Articles => Some(HintKind::Article),
        RuleKey::Prepositions => Some(HintKind::Preposition),
        RuleKey::QuestionWordOrder | RuleKey::EmbeddedQuestionOrder | RuleKey::WordOrder => {
            Some(HintKind::WordOrder)
        }
        RuleKey::PluralAndCountable | RuleKey::Comparatives => Some(HintKind::WordForm),
        RuleKey::GerundVsInfinitive | RuleKey::ModalVerbs => Some(HintKind::VerbForm),
        RuleKey::WordChoice => Some(HintKind::WordChoice),
        RuleKey::Collocation => Some(HintKind::Collocation),
        RuleKey::Other => None,
    }
}

fn sorted(words: &[String]) -> Vec<&str> {
    let mut sorted: Vec<&str> = words.iter().map(String::as_str).collect();
    sorted.sort_unstable();
    sorted
}

fn kind_of_diff(said: &str, corrected: &str) -> HintKind {
    let before = sentence_words(said);
    let after = sentence_words(corrected);
    if before != after && sorted(&before) == sorted(&after) {
        return HintKind::WordOrder;
    }
    let dropped = changed_word_indexes(corrected, said)
        .into_iter()
        .filter_map(|index| before.get(index));
    let added = changed_word_indexes(said, corrected)
        .into_iter()
        .filter_map(|index| after.get(index));
    let changed: Vec<&str> = dropped.chain(added).map(String::as_str).collect();
    let all_in =
        |list: &[&str]| !changed.is_empty() && changed.iter().all(|word| list.contains(word));
    if all_in(&ARTICLES) {
        HintKind::Article
    } else if all_in(&PREPOSITIONS) {
        HintKind::Preposition
    } else if changed
        .iter()
        .any(|word| TENSE_WORDS.contains(word) || word.ends_with("ed"))
    {
        HintKind::Tense
    } else {
        HintKind::Grammar
    }
}

pub fn hint_of(rule: Option<RuleKey>, said: &str, corrected: &str) -> HintKind {
    rule.and_then(kind_of_rule)
        .unwrap_or_else(|| kind_of_diff(said, corrected))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct FlaggedWord {
    pub text: String,
    pub flagged: bool,
}

pub fn flagged_words(said: &str, corrected: &str) -> Vec<FlaggedWord> {
    let words: Vec<&str> = said.split_whitespace().collect();
    let mut flagged: BTreeSet<usize> = changed_word_indexes(corrected, said);
    if flagged.is_empty() && !words.is_empty() {
        let point = first_difference(said, corrected).min(words.len());
        if point > 0 {
            flagged.insert(point - 1);
        }
        if point < words.len() {
            flagged.insert(point);
        }
    }
    words
        .into_iter()
        .enumerate()
        .map(|(index, text)| FlaggedWord {
            text: text.to_string(),
            flagged: flagged.contains(&index),
        })
        .collect()
}

pub fn is_self_fixed(item: &LockInItem, answer: &str, input: InputKind) -> bool {
    if answer.trim().is_empty() {
        return false;
    }
    let spoken = input == InputKind::Spoken;
    let versions = std::iter::once(&item.corrected).chain(item.accepted.iter());
    (spoken && said_close_enough(&item.corrected, &item.gaps, answer))
        || versions.into_iter().any(|version| {
            same_sentence(version, answer) || (spoken && said_in_order(version, answer))
        })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SelfFixPrompt {
    pub mistake_id: u64,
    pub question: String,
    pub context: Option<AnswerContext>,
    pub said_words: Vec<FlaggedWord>,
    pub hint_kind: HintKind,
    pub hint_label: String,
    pub hint_line: String,
    pub prefill: String,
}

pub fn prompt_of(item: &LockInItem) -> SelfFixPrompt {
    let kind = hint_of(item.rule_key, &item.said, &item.corrected);
    SelfFixPrompt {
        mistake_id: item.mistake_id,
        question: item.question.clone(),
        context: item.context.clone(),
        said_words: flagged_words(&item.said, &item.corrected),
        hint_kind: kind,
        hint_label: kind.label().to_string(),
        hint_line: kind.line().to_string(),
        prefill: item.said.clone(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SelfFixResult {
    pub passed: bool,
    pub shown: bool,
    pub note: String,
    pub keep: String,
    pub typed: Option<Vec<DiffWord>>,
    pub explanation: String,
    pub contrast: Vec<ContrastLine>,
    pub new_step: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DebriefSelfFix {
    pub prompt: SelfFixPrompt,
    pub result: Option<SelfFixResult>,
}

pub fn fix_note(passed: bool, shown: bool) -> &'static str {
    match (passed, shown) {
        (true, _) => FIXED_NOTE,
        (false, true) => SHOWN_NOTE,
        (false, false) => MISS_NOTE,
    }
}

pub fn typed_miss(
    item: &LockInItem,
    answer: &str,
    input: Option<InputKind>,
    passed: bool,
) -> Option<Vec<DiffWord>> {
    (input == Some(InputKind::Typed) && !passed && !answer.trim().is_empty())
        .then(|| typed_diff(answer, &item.corrected))
}

pub fn result_of(
    item: &LockInItem,
    answer: &str,
    input: Option<InputKind>,
    passed: bool,
    new_step: Option<u8>,
) -> SelfFixResult {
    let shown = input.is_none();
    SelfFixResult {
        passed,
        shown,
        note: fix_note(passed, shown).to_string(),
        keep: item.corrected.clone(),
        typed: typed_miss(item, answer, input, passed),
        explanation: item.explanation.clone(),
        contrast: item.contrast.clone(),
        new_step,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mistakes::domain::typed_diff::DiffMark;

    fn item(said: &str, corrected: &str, accepted: &[&str]) -> LockInItem {
        LockInItem {
            mistake_id: 7,
            rule_key: None,
            question: "Where were you?".into(),
            said: said.into(),
            corrected: corrected.into(),
            gaps: Vec::new(),
            accepted: accepted.iter().map(|text| (*text).to_string()).collect(),
            explanation: "Because.".into(),
            contrast: Vec::new(),
            context: None,
            calque: None,
            reason: None,
        }
    }

    #[test]
    fn a_rule_decides_the_kind_of_hint() {
        let kind = |rule| hint_of(Some(rule), "x", "y");
        assert_eq!(kind(RuleKey::PastPerfect), HintKind::Tense);
        assert_eq!(kind(RuleKey::Conditionals), HintKind::Tense);
        assert_eq!(kind(RuleKey::SubjectVerbAgreement), HintKind::Agreement);
        assert_eq!(kind(RuleKey::Articles), HintKind::Article);
        assert_eq!(kind(RuleKey::Prepositions), HintKind::Preposition);
        assert_eq!(kind(RuleKey::EmbeddedQuestionOrder), HintKind::WordOrder);
        assert_eq!(kind(RuleKey::Comparatives), HintKind::WordForm);
        assert_eq!(kind(RuleKey::ModalVerbs), HintKind::VerbForm);
        assert_eq!(kind(RuleKey::WordChoice), HintKind::WordChoice);
        assert_eq!(kind(RuleKey::Collocation), HintKind::Collocation);
    }

    #[test]
    fn without_a_rule_the_word_diff_decides() {
        let kind = |said, corrected| hint_of(None, said, corrected);
        assert_eq!(
            kind("I like very much it", "I like it very much"),
            HintKind::WordOrder
        );
        assert_eq!(kind("I saw dog", "I saw a dog"), HintKind::Article);
        assert_eq!(
            kind("I live at London", "I live in London"),
            HintKind::Preposition
        );
        assert_eq!(
            kind("I am here since May", "I have been here since May"),
            HintKind::Tense
        );
        assert_eq!(kind("I walk there", "I walked there"), HintKind::Tense);
        assert_eq!(kind("She like it", "She likes it"), HintKind::Grammar);
        assert_eq!(
            hint_of(Some(RuleKey::Other), "I go", "I went"),
            HintKind::Grammar
        );
    }

    #[test]
    fn every_kind_has_a_label_and_a_line_that_is_not_the_answer() {
        let kinds = [
            HintKind::Tense,
            HintKind::WordOrder,
            HintKind::Preposition,
            HintKind::Article,
            HintKind::Agreement,
            HintKind::VerbForm,
            HintKind::WordForm,
            HintKind::Collocation,
            HintKind::WordChoice,
            HintKind::Grammar,
        ];
        for kind in kinds {
            assert!(!kind.label().is_empty() && kind.line().ends_with(['.', '?']));
        }
    }

    fn marked(words: &[FlaggedWord]) -> Vec<&str> {
        words
            .iter()
            .filter(|word| word.flagged)
            .map(|word| word.text.as_str())
            .collect()
    }

    #[test]
    fn the_changed_words_of_the_said_fragment_are_flagged() {
        let words = flagged_words("I was there since May", "I have been there since May");
        assert_eq!(words.len(), 5);
        assert_eq!(marked(&words), ["was"]);
        let words = flagged_words("I like it very much, really", "I like it a lot, really");
        assert_eq!(marked(&words), ["very", "much,"]);
    }

    #[test]
    fn a_missing_word_flags_the_words_on_both_sides_of_the_gap() {
        let words = flagged_words("I saw dog yesterday", "I saw a dog yesterday");
        assert_eq!(marked(&words), ["saw", "dog"]);
        let words = flagged_words("I saw", "I saw a dog");
        assert_eq!(marked(&words), ["saw"]);
    }

    #[test]
    fn a_typed_fix_must_match_the_version_to_keep_or_an_accepted_one() {
        let item = item(
            "I am slightly tired",
            "I am a bit tired",
            &["I am rather tired"],
        );
        assert!(is_self_fixed(&item, "i am a bit tired.", InputKind::Typed));
        assert!(is_self_fixed(&item, "I am rather tired", InputKind::Typed));
        assert!(!is_self_fixed(
            &item,
            "I am slightly tired",
            InputKind::Typed
        ));
        assert!(!is_self_fixed(&item, "  ", InputKind::Typed));
        assert!(!is_self_fixed(
            &item,
            "well I am a bit tired really",
            InputKind::Typed
        ));
    }

    #[test]
    fn a_spoken_fix_may_carry_extra_words_around_it() {
        let item = item(
            "I am slightly tired",
            "I am a bit tired",
            &["I am rather tired"],
        );
        assert!(is_self_fixed(
            &item,
            "well I am a bit tired really",
            InputKind::Spoken
        ));
        assert!(is_self_fixed(
            &item,
            "I am rather tired today",
            InputKind::Spoken
        ));
        assert!(!is_self_fixed(
            &item,
            "I am slightly tired",
            InputKind::Spoken
        ));
    }

    #[test]
    fn the_prompt_marks_the_sentence_and_hints_without_the_answer() {
        let mut item = item("I was there since May", "I have been there since May", &[]);
        item.rule_key = Some(RuleKey::PastSimpleVsPresentPerfect);
        let prompt = prompt_of(&item);
        assert_eq!(prompt.hint_kind, HintKind::Tense);
        assert_eq!(prompt.hint_label, "Tense");
        assert_eq!(prompt.prefill, "I was there since May");
        assert!(!prompt.hint_line.contains("have been"));
    }

    #[test]
    fn the_result_tells_a_hit_a_miss_and_a_shown_answer_apart() {
        let item = item("I was there", "I have been there", &[]);
        let hit = result_of(
            &item,
            "I have been there",
            Some(InputKind::Typed),
            true,
            Some(2),
        );
        assert_eq!((hit.note.as_str(), hit.new_step), (FIXED_NOTE, Some(2)));
        assert!(hit.typed.is_none() && !hit.shown);

        let miss = result_of(
            &item,
            "I had been there",
            Some(InputKind::Typed),
            false,
            None,
        );
        assert_eq!(miss.note, MISS_NOTE);
        let typed = miss.typed.unwrap();
        assert!(typed.iter().any(|word| word.mark == DiffMark::Wrong));
        assert_eq!(miss.keep, "I have been there");

        let spoken = result_of(
            &item,
            "I had been there",
            Some(InputKind::Spoken),
            false,
            None,
        );
        assert!(spoken.typed.is_none());

        let shown = result_of(&item, "", None, false, None);
        assert_eq!(shown.note, SHOWN_NOTE);
        assert!(shown.shown && shown.typed.is_none());
    }
}
