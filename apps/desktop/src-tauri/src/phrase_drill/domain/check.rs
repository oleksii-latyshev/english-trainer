use crate::mistakes::domain::answer::{said_in_order, same_sentence};
use crate::mistakes::domain::typed_diff::{typed_diff, DiffWord};
use crate::mistakes::domain::words::tokens;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SayWord {
    pub text: String,
    pub said: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FillCheck {
    pub passed: bool,
    pub diff: Vec<DiffWord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SayCheck {
    pub passed: bool,
    pub words: Vec<SayWord>,
}

pub fn check_fill(expected: &str, typed: &str) -> FillCheck {
    let passed = same_sentence(typed, expected);
    FillCheck {
        passed,
        diff: if passed {
            Vec::new()
        } else {
            typed_diff(typed, expected)
        },
    }
}

fn words_said(form: &str, spoken: &[String]) -> Vec<SayWord> {
    tokens(form)
        .into_iter()
        .map(|text| SayWord {
            said: spoken.contains(&text),
            text,
        })
        .collect()
}

fn said_count(words: &[SayWord]) -> usize {
    words.iter().filter(|word| word.said).count()
}

pub fn check_say(forms: &[String], transcript: &str) -> SayCheck {
    if let Some(form) = forms.iter().find(|form| said_in_order(form, transcript)) {
        let words = tokens(form)
            .into_iter()
            .map(|text| SayWord { text, said: true })
            .collect();
        return SayCheck {
            passed: true,
            words,
        };
    }
    let spoken = tokens(transcript);
    let mut best: Vec<SayWord> = Vec::new();
    for form in forms {
        let candidate = words_said(form, &spoken);
        if best.is_empty() || said_count(&candidate) > said_count(&best) {
            best = candidate;
        }
    }
    SayCheck {
        passed: false,
        words: best,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mistakes::domain::typed_diff::DiffMark;

    fn forms(values: &[&str]) -> Vec<String> {
        values.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn a_fill_passes_ignoring_case_punctuation_and_contractions() {
        assert!(check_fill("don't give up", "Do not give up.").passed);
        assert!(check_fill("stand out", "  STAND  out ").passed);
        assert!(check_fill("stand out", "stand out").diff.is_empty());
    }

    #[test]
    fn a_fill_miss_returns_the_word_diff_against_the_answer() {
        let check = check_fill("stand out", "stand up");
        assert!(!check.passed);
        let marks: Vec<(&str, DiffMark)> = check
            .diff
            .iter()
            .map(|word| (word.text.as_str(), word.mark))
            .collect();
        assert_eq!(
            marks,
            [
                ("stand", DiffMark::Kept),
                ("up", DiffMark::Wrong),
                ("out", DiffMark::Missing)
            ]
        );
    }

    #[test]
    fn saying_any_accepted_form_in_order_passes() {
        let check = check_say(
            &forms(&["stand out", "stood out"]),
            "I think she really stood out, yes",
        );
        assert!(check.passed);
        assert!(check.words.iter().all(|word| word.said));
        assert_eq!(check.words.len(), 2);
    }

    #[test]
    fn a_say_miss_lists_each_word_of_the_closest_form() {
        let check = check_say(
            &forms(&["stand out", "get by easily"]),
            "I want to stand up",
        );
        assert!(!check.passed);
        let said: Vec<(&str, bool)> = check
            .words
            .iter()
            .map(|word| (word.text.as_str(), word.said))
            .collect();
        assert_eq!(said, [("stand", true), ("out", false)]);
    }

    #[test]
    fn words_said_in_the_wrong_order_do_not_pass() {
        let check = check_say(&forms(&["stand out"]), "out I stand");
        assert!(!check.passed);
        assert!(check.words.iter().all(|word| word.said));
    }
}
