use super::compounds::compound_runs;
use super::words::sentence_words;
use serde::Serialize;
use std::ops::Range;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DiffMark {
    Kept,
    Wrong,
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DiffWord {
    pub text: String,
    pub mark: DiffMark,
}

fn word(text: &str, mark: DiffMark) -> DiffWord {
    DiffWord {
        text: text.to_string(),
        mark,
    }
}

pub fn unmarked(text: &str) -> Vec<DiffWord> {
    text.split_whitespace()
        .map(|text| word(text, DiffMark::Kept))
        .collect()
}

fn units(words: &[String], other: &[String]) -> Vec<(String, Range<usize>)> {
    let mut start = 0;
    compound_runs(words, other)
        .into_iter()
        .map(|run| {
            let range = start..start + run;
            start += run;
            (words[range.clone()].concat(), range)
        })
        .collect()
}

fn push_words(diff: &mut Vec<DiffWord>, words: &[&str], range: Range<usize>, mark: DiffMark) {
    diff.extend(words[range].iter().map(|text| word(text, mark)));
}

pub fn typed_diff(typed: &str, keep: &str) -> Vec<DiffWord> {
    let typed_words: Vec<&str> = typed.split_whitespace().collect();
    let keep_words: Vec<&str> = keep.split_whitespace().collect();
    let typed_keys = sentence_words(typed);
    let keep_keys = sentence_words(keep);
    let before = units(&typed_keys, &keep_keys);
    let after = units(&keep_keys, &typed_keys);
    let mut lengths = vec![vec![0usize; after.len() + 1]; before.len() + 1];
    for i in (0..before.len()).rev() {
        for j in (0..after.len()).rev() {
            lengths[i][j] = if before[i].0 == after[j].0 {
                lengths[i + 1][j + 1] + 1
            } else {
                lengths[i + 1][j].max(lengths[i][j + 1])
            };
        }
    }
    let mut diff = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < before.len() && j < after.len() {
        if before[i].0 == after[j].0 {
            push_words(&mut diff, &typed_words, before[i].1.clone(), DiffMark::Kept);
            i += 1;
            j += 1;
        } else if lengths[i + 1][j] >= lengths[i][j + 1] {
            push_words(
                &mut diff,
                &typed_words,
                before[i].1.clone(),
                DiffMark::Wrong,
            );
            i += 1;
        } else {
            push_words(
                &mut diff,
                &keep_words,
                after[j].1.clone(),
                DiffMark::Missing,
            );
            j += 1;
        }
    }
    for (_, range) in &before[i..] {
        push_words(&mut diff, &typed_words, range.clone(), DiffMark::Wrong);
    }
    for (_, range) in &after[j..] {
        push_words(&mut diff, &keep_words, range.clone(), DiffMark::Missing);
    }
    diff
}

#[cfg(test)]
mod tests {
    use super::*;
    use DiffMark::{Kept, Missing, Wrong};

    fn marks(diff: &[DiffWord]) -> Vec<(&str, DiffMark)> {
        diff.iter()
            .map(|entry| (entry.text.as_str(), entry.mark))
            .collect()
    }

    #[test]
    fn a_missing_word_is_inserted_where_it_belongs() {
        let diff = typed_diff("I been there since May", "I have been there since May.");
        assert_eq!(
            marks(&diff),
            [
                ("I", Kept),
                ("have", Missing),
                ("been", Kept),
                ("there", Kept),
                ("since", Kept),
                ("May", Kept),
            ]
        );
    }

    #[test]
    fn a_swapped_word_is_struck_before_its_replacement() {
        let diff = typed_diff("I was there since May", "I have been there since May");
        assert_eq!(
            marks(&diff),
            [
                ("I", Kept),
                ("was", Wrong),
                ("have", Missing),
                ("been", Missing),
                ("there", Kept),
                ("since", Kept),
                ("May", Kept),
            ]
        );
    }

    #[test]
    fn case_and_punctuation_do_not_count_as_differences() {
        let diff = typed_diff("i have been, there", "I have been there");
        assert!(diff.iter().all(|entry| entry.mark == Kept));
        assert_eq!(diff[2].text, "been,");
    }

    #[test]
    fn compounds_in_any_spelling_are_kept_and_only_real_changes_are_marked() {
        let diff = typed_diff(
            "people who work as front-end developer are now less important than full-stack developers",
            "people who work as frontend developers are now less important than full stack developers",
        );
        let changed: Vec<_> = marks(&diff)
            .into_iter()
            .filter(|(_, mark)| *mark != Kept)
            .collect();
        assert_eq!(changed, [("developer", Wrong), ("developers", Missing)]);
        assert!(marks(&diff).contains(&("front-end", Kept)));
        assert!(marks(&diff).contains(&("full-stack", Kept)));
        assert_eq!(
            marks(&typed_diff("I set up an e-mail", "I setup an email")),
            [
                ("I", Kept),
                ("set", Kept),
                ("up", Kept),
                ("an", Kept),
                ("e-mail", Kept),
            ]
        );
    }

    #[test]
    fn extra_words_at_the_end_are_wrong_and_missing_ones_are_missing() {
        assert_eq!(
            marks(&typed_diff("go home now", "go home")),
            [("go", Kept), ("home", Kept), ("now", Wrong)]
        );
        assert_eq!(
            marks(&typed_diff("go", "go home")),
            [("go", Kept), ("home", Missing)]
        );
    }
}
