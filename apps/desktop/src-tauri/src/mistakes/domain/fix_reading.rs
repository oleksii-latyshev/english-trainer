use super::answer::{normalize, same_sentence};
use super::compounds::joined_compounds;
use super::rules::RuleKey;
use super::self_fix::{hint_of, HintKind, ARTICLES, PREPOSITIONS};
use super::words::matched_pairs;
use std::ops::Range;

const MAX_SLIPS: usize = 2;
const MAX_MOVED_WORDS: usize = 3;
const NEGATIONS: [&str; 3] = ["not", "never", "no"];
const OBJECT_STARTS: [&str; 20] = [
    "a", "an", "the", "my", "your", "his", "her", "its", "our", "their", "this", "that", "these",
    "those", "me", "you", "him", "us", "them", "it",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixReading {
    Slip { keep: String },
    Different,
    Missed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WordClass {
    Article,
    Preposition,
    Content,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MainPart {
    Articles,
    Prepositions,
    Content,
    Unclear,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Edit {
    before: Range<usize>,
    after: Range<usize>,
}

struct Correction {
    said: Vec<String>,
    version: Vec<String>,
    answer: Vec<String>,
    edits: Vec<Edit>,
    kind: HintKind,
}

fn class_of(word: &str) -> WordClass {
    if ARTICLES.contains(&word) {
        WordClass::Article
    } else if PREPOSITIONS.contains(&word) {
        WordClass::Preposition
    } else {
        WordClass::Content
    }
}

fn split(text: &str) -> Vec<String> {
    normalize(text)
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

fn edits_between(before: &[String], after: &[String]) -> Vec<Edit> {
    let end = (before.len(), after.len());
    let (mut left, mut right) = (0, 0);
    let mut edits = Vec::new();
    for (i, j) in matched_pairs(before, after).into_iter().chain([end]) {
        if left < i || right < j {
            edits.push(Edit {
                before: left..i,
                after: right..j,
            });
        }
        (left, right) = (i + 1, j + 1);
    }
    edits
}

fn cuts(point: usize, range: &Range<usize>) -> bool {
    range.start < point && point < range.end
}

fn overlaps(left: &Range<usize>, right: &Range<usize>) -> bool {
    left.start < right.end && right.start < left.end
}

fn touches(left: &Range<usize>, right: &Range<usize>) -> bool {
    overlaps(left, right)
        || ((left.is_empty() || right.is_empty())
            && left.start <= right.end
            && right.start <= left.end)
}

fn is_preposition_in_use(words: &[String], index: usize) -> bool {
    words[index] != "to"
        || words
            .get(index + 1)
            .is_some_and(|next| OBJECT_STARTS.contains(&next.as_str()))
}

impl Correction {
    fn new(said: &str, version: &str, answer: &str, rule: Option<RuleKey>) -> Self {
        let typed = split(answer);
        let kept = joined_compounds(&split(version), &typed);
        let typed = joined_compounds(&typed, &kept);
        let own = joined_compounds(&split(said), &kept);
        Self {
            edits: edits_between(&own, &kept),
            kind: hint_of(rule, said, version),
            said: own,
            version: kept,
            answer: typed,
        }
    }

    fn changes(&self, edit: &Edit, class: WordClass) -> bool {
        self.said[edit.before.clone()]
            .iter()
            .chain(&self.version[edit.after.clone()])
            .any(|word| class_of(word) == class)
    }

    fn main_part(&self) -> MainPart {
        let changed = |class| self.edits.iter().any(|edit| self.changes(edit, class));
        let articles = changed(WordClass::Article);
        let prepositions = changed(WordClass::Preposition);
        match self.kind {
            HintKind::Article if articles => MainPart::Articles,
            HintKind::Preposition if prepositions => MainPart::Prepositions,
            HintKind::Article | HintKind::Preposition => MainPart::Unclear,
            _ if changed(WordClass::Content) => MainPart::Content,
            _ if articles && prepositions => MainPart::Unclear,
            _ if articles => MainPart::Articles,
            _ => MainPart::Prepositions,
        }
    }

    fn main_edits(&self, main: MainPart) -> Vec<&Edit> {
        self.edits
            .iter()
            .filter(|edit| match main {
                MainPart::Articles => self.changes(edit, WordClass::Article),
                MainPart::Prepositions => self.changes(edit, WordClass::Preposition),
                MainPart::Content => self.changes(edit, WordClass::Content),
                MainPart::Unclear => true,
            })
            .collect()
    }

    fn is_small_slip(&self, slip: &Edit, main: MainPart) -> bool {
        let may_slip = |words: &[String], index: usize| match class_of(&words[index]) {
            WordClass::Article => main != MainPart::Articles,
            WordClass::Preposition => {
                main != MainPart::Prepositions && is_preposition_in_use(words, index)
            }
            WordClass::Content => false,
        };
        slip.before.len() <= 1
            && slip.after.len() <= 1
            && slip
                .before
                .clone()
                .all(|index| may_slip(&self.version, index))
            && slip
                .after
                .clone()
                .all(|index| may_slip(&self.answer, index))
    }

    fn is_left_as_said(&self, slip: &Edit, main_edits: &[&Edit]) -> bool {
        self.edits.iter().any(|edit| {
            !main_edits.contains(&edit)
                && edit.after == slip.before
                && self.said[edit.before.clone()] == self.answer[slip.after.clone()]
        })
    }

    fn keeps_main_words(&self, slip: &Edit, main_edits: &[&Edit]) -> bool {
        let brings_back = |word: &String| {
            main_edits
                .iter()
                .any(|edit| self.said[edit.before.clone()].contains(word))
        };
        let breaks_in = main_edits.iter().any(|edit| {
            overlaps(&slip.before, &edit.after) || cuts(slip.before.start, &edit.after)
        });
        !breaks_in && !self.answer[slip.after.clone()].iter().any(brings_back)
    }

    fn has_only_small_slips(&self, main: MainPart, main_edits: &[&Edit]) -> bool {
        let slips = edits_between(&self.version, &self.answer);
        slips.len() <= MAX_SLIPS
            && slips.iter().all(|slip| match main {
                MainPart::Unclear => false,
                MainPart::Content => {
                    self.is_small_slip(slip, main) && self.keeps_main_words(slip, main_edits)
                }
                MainPart::Articles | MainPart::Prepositions => {
                    self.is_small_slip(slip, main) || self.is_left_as_said(slip, main_edits)
                }
            })
    }

    fn has_only_moved_words(&self, main: MainPart, main_edits: &[&Edit]) -> bool {
        let sorted = |words: &[String]| {
            let mut words = words.to_vec();
            words.sort_unstable();
            words
        };
        if main != MainPart::Content
            || self.kind == HintKind::WordOrder
            || self.version.len() != self.answer.len()
            || sorted(&self.said) == sorted(&self.version)
        {
            return false;
        }
        let pairs = || self.version.iter().zip(&self.answer);
        let start = pairs().take_while(|(kept, typed)| kept == typed).count();
        let same_end = pairs()
            .rev()
            .take_while(|(kept, typed)| kept == typed)
            .count();
        let end = self.version.len().saturating_sub(same_end).max(start);
        let kept = &self.version[start..end];
        let typed = &self.answer[start..end];
        if kept.iter().any(|word| NEGATIONS.contains(&word.as_str())) {
            return false;
        }
        let holds_main =
            |range: Range<usize>| main_edits.iter().any(|edit| overlaps(&range, &edit.after));
        (1..kept.len()).any(|cut| {
            let (first, second) = kept.split_at(cut);
            cut.min(kept.len() - cut) <= MAX_MOVED_WORDS
                && typed.starts_with(second)
                && typed.ends_with(first)
                && !(holds_main(start..start + cut) && holds_main(start + cut..end))
                && [start, start + cut, end]
                    .into_iter()
                    .all(|point| !main_edits.iter().any(|edit| cuts(point, &edit.after)))
        })
    }

    fn is_main_part_untouched(&self, main_edits: &[&Edit]) -> bool {
        let attempts = edits_between(&self.said, &self.answer);
        !main_edits.iter().any(|edit| {
            attempts
                .iter()
                .any(|attempt| touches(&attempt.before, &edit.before))
        })
    }

    fn reading(&self, version: &str) -> FixReading {
        let main = self.main_part();
        let main_edits = self.main_edits(main);
        if self.is_main_part_untouched(&main_edits) {
            FixReading::Missed
        } else if self.has_only_small_slips(main, &main_edits)
            || self.has_only_moved_words(main, &main_edits)
        {
            FixReading::Slip {
                keep: version.to_string(),
            }
        } else {
            FixReading::Different
        }
    }
}

pub fn read_fix(
    said: &str,
    corrected: &str,
    accepted: &[String],
    rule: Option<RuleKey>,
    answer: &str,
) -> FixReading {
    if same_sentence(said, answer) {
        return FixReading::Missed;
    }
    let readings: Vec<FixReading> = std::iter::once(corrected)
        .chain(accepted.iter().map(String::as_str))
        .map(|version| Correction::new(said, version, answer, rule).reading(version))
        .collect();
    let is_different = readings.contains(&FixReading::Different);
    readings
        .into_iter()
        .find(|reading| matches!(reading, FixReading::Slip { .. }))
        .unwrap_or(if is_different {
            FixReading::Different
        } else {
            FixReading::Missed
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Case {
        said: &'static str,
        corrected: &'static str,
        accepted: Vec<String>,
        rule: Option<RuleKey>,
    }

    impl Case {
        fn read(&self, answer: &str) -> FixReading {
            read_fix(self.said, self.corrected, &self.accepted, self.rule, answer)
        }

        fn slips(&self, answer: &str) -> bool {
            self.read(answer)
                == FixReading::Slip {
                    keep: self.corrected.to_string(),
                }
        }
    }

    fn case(rule: RuleKey, said: &'static str, corrected: &'static str) -> Case {
        Case {
            said,
            corrected,
            accepted: Vec::new(),
            rule: Some(rule),
        }
    }

    fn perfect() -> Case {
        case(
            RuleKey::PastSimpleVsPresentPerfect,
            "I always walk with the dog in the park since May",
            "I have always walked with the dog in the park since May",
        )
    }

    #[test]
    fn the_main_rule_fixed_with_a_word_order_slip_passes() {
        assert!(perfect().slips("I have walked always with the dog in the park since May"));
        assert!(perfect().slips("I always have walked with the dog in the park since May"));
    }

    #[test]
    fn the_main_rule_fixed_with_an_extra_missing_or_other_small_word_passes() {
        let case = perfect();
        assert!(case.slips("I have always walked the dog in the park since May"));
        assert!(case.slips("I have always walked with the dog at the park since May"));
        assert!(case.slips("I have always walked with dog in the park since May"));
        let listen = case_of_wording();
        assert!(listen.slips("I told to him about the plan"));
    }

    fn case_of_wording() -> Case {
        case(
            RuleKey::WordChoice,
            "I said him about the plan",
            "I told him about the plan",
        )
    }

    #[test]
    fn a_small_word_the_learner_left_as_it_was_is_a_slip() {
        let case = case(
            RuleKey::PastSimpleVsPresentPerfect,
            "We use this tool since three years",
            "We have used this tool for three years",
        );
        assert!(case.slips("We have used this tool since three years"));
    }

    #[test]
    fn the_unchanged_original_and_an_untouched_main_part_are_missed() {
        let case = perfect();
        assert_eq!(case.read(case.said), FixReading::Missed);
        assert_eq!(
            case.read("i always walk with the dog, in the park since May!"),
            FixReading::Missed
        );
        assert_eq!(
            case.read("I always walk with the dog in a park since May"),
            FixReading::Missed
        );
    }

    #[test]
    fn a_wrong_answer_never_passes() {
        let case = perfect();
        for answer in [
            "I had always walked with the dog in the park since May",
            "I have always walk with the dog in the park since May",
            "I am always walking with the dog in the park since May",
            "I always walked with the dog in the park since May",
            "I have not always walked with the dog in the park since May",
            "I have always walked with the cat in the park since May",
            "always walked I have with the dog in the park since May",
            "I have always walked dog in park May",
        ] {
            assert_eq!(case.read(answer), FixReading::Different, "{answer}");
        }
    }

    #[test]
    fn a_valid_alternative_is_different_and_not_missed() {
        assert_eq!(
            perfect().read("I have been walking with the dog in the park since May"),
            FixReading::Different
        );
        assert_eq!(
            case_of_wording().read("I explained the plan to him"),
            FixReading::Different
        );
    }

    #[test]
    fn a_slip_next_to_an_accepted_version_keeps_that_version() {
        let mut case = case_of_wording();
        case.accepted = vec!["I explained the plan to my boss".into()];
        assert_eq!(
            case.read("I explained plan to my boss"),
            FixReading::Slip {
                keep: "I explained the plan to my boss".into()
            }
        );
    }

    #[test]
    fn a_preposition_mistake_needs_every_preposition_right() {
        let case = case(
            RuleKey::Prepositions,
            "We arrived to the office at Monday",
            "We arrived at the office on Monday",
        );
        assert!(case.slips("We arrived at office on Monday"));
        assert_eq!(
            case.read("We arrived at the office at Monday"),
            FixReading::Different
        );
        assert_eq!(
            case.read("We arrived in the office on Monday"),
            FixReading::Different
        );
    }

    #[test]
    fn a_preposition_fixed_beside_another_mistake_left_as_it_was_passes() {
        let case = case(
            RuleKey::Prepositions,
            "She depend of her team",
            "She depends on her team",
        );
        assert_eq!(case.read("She depend on her team"), FixReading::Different);
        let apart = case_with_two_mistakes();
        assert!(apart.slips("She work hard and relies on her team"));
        assert_eq!(
            apart.read("She works hard and relies of her team"),
            FixReading::Missed
        );
    }

    fn case_with_two_mistakes() -> Case {
        case(
            RuleKey::Prepositions,
            "She work hard and relies of her team",
            "She works hard and relies on her team",
        )
    }

    #[test]
    fn an_article_mistake_needs_every_article_right() {
        let case = case(
            RuleKey::Articles,
            "I found job in the city",
            "I found a job in the city",
        );
        assert!(case.slips("I found a job at the city"));
        assert_eq!(
            case.read("I found the job in the city"),
            FixReading::Different
        );
        assert_eq!(case.read("I found a job in city"), FixReading::Different);
    }

    #[test]
    fn a_word_that_was_to_go_does_not_come_back_as_a_slip() {
        let case = case(
            RuleKey::WordChoice,
            "We speak about it every day",
            "We discuss it every day",
        );
        assert_eq!(
            case.read("We discuss about it every day"),
            FixReading::Different
        );
        let deleted = Case {
            said: "We discussed about the plan",
            corrected: "We discussed the plan",
            accepted: Vec::new(),
            rule: None,
        };
        assert!(deleted.slips("We discussed a plan"));
        assert_eq!(
            deleted.read("We discussed on the plan"),
            FixReading::Different
        );
    }

    #[test]
    fn the_to_of_a_verb_is_never_a_small_slip() {
        let case = case(
            RuleKey::FutureForms,
            "I will to visit him tomorrow",
            "I am going to visit him tomorrow",
        );
        assert_eq!(
            case.read("I am going visit him tomorrow"),
            FixReading::Different
        );
    }

    #[test]
    fn a_word_order_mistake_is_not_forgiven_as_a_word_order_slip() {
        let case = case(
            RuleKey::EmbeddedQuestionOrder,
            "I wonder what is the reason of it",
            "I wonder what the reason of it is",
        );
        assert_eq!(
            case.read("I wonder what the reason is of it"),
            FixReading::Different
        );
        assert!(case.slips("I wonder what the reason for it is"));
    }

    #[test]
    fn a_moved_negation_is_not_a_slip() {
        let case = case(
            RuleKey::PastSimpleVsPresentPerfect,
            "I did not say yet that it works",
            "I have not said yet that it works",
        );
        assert_eq!(
            case.read("I have said yet that it not works"),
            FixReading::Different
        );
    }
}
