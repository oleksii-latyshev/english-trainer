use super::words::sentence_words;
use serde::Serialize;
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

pub fn typed_diff(typed: &str, keep: &str) -> Vec<DiffWord> {
    let typed_words: Vec<&str> = typed.split_whitespace().collect();
    let keep_words: Vec<&str> = keep.split_whitespace().collect();
    let before = sentence_words(typed);
    let after = sentence_words(keep);
    let mut lengths = vec![vec![0usize; after.len() + 1]; before.len() + 1];
    for i in (0..before.len()).rev() {
        for j in (0..after.len()).rev() {
            lengths[i][j] = if before[i] == after[j] {
                lengths[i + 1][j + 1] + 1
            } else {
                lengths[i + 1][j].max(lengths[i][j + 1])
            };
        }
    }
    let mut diff = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < before.len() && j < after.len() {
        if before[i] == after[j] {
            diff.push(word(typed_words[i], DiffMark::Kept));
            i += 1;
            j += 1;
        } else if lengths[i + 1][j] >= lengths[i][j + 1] {
            diff.push(word(typed_words[i], DiffMark::Wrong));
            i += 1;
        } else {
            diff.push(word(keep_words[j], DiffMark::Missing));
            j += 1;
        }
    }
    diff.extend(
        typed_words[i..]
            .iter()
            .map(|text| word(text, DiffMark::Wrong)),
    );
    diff.extend(
        keep_words[j..]
            .iter()
            .map(|text| word(text, DiffMark::Missing)),
    );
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
