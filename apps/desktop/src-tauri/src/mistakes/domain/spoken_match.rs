use super::answer::{normalize, said_in_order};
use super::compounds::{compound_runs, joined_compounds};
use super::lesson::WordRange;

pub const MAX_SPOKEN_SLIPS: usize = 2;
const ARTICLES: [&str; 3] = ["a", "an", "the"];
const NO_MATCH: usize = usize::MAX;
const MIN_STEM_CHARS: usize = 3;

struct TargetWord {
    text: String,
    in_gap: bool,
}

fn target_words(corrected: &str, gaps: &[WordRange]) -> Vec<TargetWord> {
    corrected
        .split_whitespace()
        .enumerate()
        .flat_map(|(index, word)| {
            let in_gap = gaps.iter().any(|gap| (gap.start..gap.end).contains(&index));
            normalize(word)
                .split_whitespace()
                .map(|text| TargetWord {
                    text: text.to_string(),
                    in_gap,
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

fn joined_target(target: &[TargetWord], heard: &[&str]) -> Vec<TargetWord> {
    let texts: Vec<&str> = target.iter().map(|word| word.text.as_str()).collect();
    let mut start = 0;
    compound_runs(&texts, heard)
        .into_iter()
        .map(|run| {
            let pieces = &target[start..start + run];
            start += run;
            TargetWord {
                text: pieces.iter().map(|word| word.text.as_str()).collect(),
                in_gap: pieces.iter().any(|word| word.in_gap),
            }
        })
        .collect()
}

fn is_article(word: &str) -> bool {
    ARTICLES.contains(&word)
}

fn number_slip(expected: &str, heard: &str) -> bool {
    expected.len().min(heard.len()) >= MIN_STEM_CHARS
        && ["s", "es"].iter().any(|ending| {
            heard.strip_suffix(ending) == Some(expected)
                || expected.strip_suffix(ending) == Some(heard)
        })
}

fn plus_slip(cost: usize) -> usize {
    cost.saturating_add(1)
}

fn fewest_slips(target: &[TargetWord], heard: &[&str]) -> usize {
    let (n, m) = (target.len(), heard.len());
    let mut slips = vec![vec![NO_MATCH; m + 1]; n + 1];
    for row in (0..=n).rev() {
        for column in (0..=m).rev() {
            if row == n {
                slips[row][column] = 0;
                continue;
            }
            let word = &target[row];
            let mut best = NO_MATCH;
            if !word.in_gap && is_article(&word.text) {
                best = best.min(plus_slip(slips[row + 1][column]));
            }
            if let Some(said) = heard.get(column) {
                if *said == word.text {
                    best = best.min(slips[row + 1][column + 1]);
                } else if !word.in_gap && number_slip(&word.text, said) {
                    best = best.min(plus_slip(slips[row + 1][column + 1]));
                }
                if row > 0 && is_article(said) {
                    best = best.min(plus_slip(slips[row][column + 1]));
                }
            }
            slips[row][column] = best;
        }
    }
    (0..=m)
        .map(|start| slips[0][start])
        .min()
        .unwrap_or(NO_MATCH)
}

pub fn said_close_enough(corrected: &str, gaps: &[WordRange], spoken: &str) -> bool {
    if said_in_order(corrected, spoken) {
        return true;
    }
    let target = target_words(corrected, gaps);
    let heard = normalize(spoken);
    let heard: Vec<&str> = heard.split_whitespace().collect();
    let target_texts: Vec<&str> = target.iter().map(|word| word.text.as_str()).collect();
    let joined_heard = joined_compounds(&heard, &target_texts);
    let target = joined_target(&target, &heard);
    let heard: Vec<&str> = joined_heard.iter().map(String::as_str).collect();
    !target.is_empty() && !heard.is_empty() && fewest_slips(&target, &heard) <= MAX_SPOKEN_SLIPS
}

#[cfg(test)]
mod tests {
    use super::*;

    const SERVICES: &str = "But in the end, when I started using my services myself, I found out that the service is slightly tricky, and I don't receive enough response from it";

    fn gap(start: usize, end: usize) -> Vec<WordRange> {
        vec![WordRange { start, end }]
    }

    #[test]
    fn a_plural_slip_outside_the_fix_passes_when_the_fix_is_said() {
        assert!(said_close_enough(
            SERVICES,
            &gap(18, 19),
            "But in the end, when I started using my service myself, I found out that the service is slightly tricky and I don't receive enough response from it."
        ));
    }

    #[test]
    fn the_fix_itself_must_be_said_exactly() {
        assert!(!said_close_enough(
            SERVICES,
            &gap(18, 19),
            "But in the end, when I started using my services myself, I found out that the service is a little bit tricky, and I don't receive enough response from it"
        ));
        assert!(!said_close_enough(
            "I recently came across a site with this problem",
            &gap(2, 5),
            "I recently came across the site with this problem"
        ));
        assert!(!said_close_enough(
            "I have worked there",
            &gap(1, 2),
            "I worked there"
        ));
    }

    #[test]
    fn a_dropped_or_extra_article_outside_the_fix_passes() {
        let gaps = gap(1, 3);
        assert!(said_close_enough(
            "I have been to the office since May",
            &gaps,
            "I have been to office since May"
        ));
        assert!(said_close_enough(
            "I have been there since May",
            &gaps,
            "well, I have been there since the May"
        ));
    }

    #[test]
    fn a_missing_or_changed_word_that_is_not_noise_fails() {
        assert!(!said_close_enough(
            "I recently came across a site with this problem",
            &gap(2, 5),
            "I came across a site with this problem"
        ));
        assert!(!said_close_enough(
            "I have been there since May",
            &gap(1, 3),
            "I have been here since May"
        ));
    }

    #[test]
    fn compounds_in_any_spelling_are_not_slips() {
        assert!(said_close_enough(
            "people who work as frontend developers are now less important than full stack developers",
            &gap(4, 5),
            "people who work as front-end developer are now less important than full-stack developers"
        ));
        assert!(said_close_enough(
            "I set up an e-mail account",
            &gap(1, 3),
            "I setup the email account"
        ));
    }

    #[test]
    fn more_than_two_slips_fail() {
        assert!(said_close_enough(
            "the cat saw the dogs",
            &[],
            "cat saw the dog"
        ));
        assert!(!said_close_enough(
            "the cat saw the dogs near the trees",
            &[],
            "cat saw dog near the tree"
        ));
    }

    #[test]
    fn the_exact_wording_inside_a_longer_answer_still_passes() {
        assert!(said_close_enough(
            "I have worked there.",
            &gap(1, 2),
            "well, I have worked there for years"
        ));
        assert!(!said_close_enough("I have worked there.", &gap(1, 2), ""));
    }
}
