use super::{ShadowTake, ShadowWord};
use crate::mistakes::{sentence_words, tokens};

pub fn check_take(sentence: &str, transcript: &str) -> ShadowTake {
    let shown: Vec<&str> = sentence.split_whitespace().collect();
    let wanted = sentence_words(sentence);
    let said = tokens(transcript);
    let matched = matched_positions(&wanted, &said);
    let words: Vec<ShadowWord> = shown
        .iter()
        .enumerate()
        .map(|(position, text)| ShadowWord {
            text: (*text).to_string(),
            heard: wanted[position].is_empty() || matched[position],
        })
        .collect();
    let counted = wanted.iter().filter(|word| !word.is_empty());
    let total = counted.count();
    let heard = (0..wanted.len())
        .filter(|position| !wanted[*position].is_empty() && matched[*position])
        .count();
    ShadowTake {
        words,
        heard: u32::try_from(heard).unwrap_or(u32::MAX),
        total: u32::try_from(total).unwrap_or(u32::MAX),
    }
}

fn matched_positions(wanted: &[String], said: &[String]) -> Vec<bool> {
    let mut lengths = vec![vec![0usize; said.len() + 1]; wanted.len() + 1];
    for i in (0..wanted.len()).rev() {
        for j in (0..said.len()).rev() {
            lengths[i][j] = if !wanted[i].is_empty() && wanted[i] == said[j] {
                lengths[i + 1][j + 1] + 1
            } else {
                lengths[i + 1][j].max(lengths[i][j + 1])
            };
        }
    }
    let mut matched = vec![false; wanted.len()];
    let (mut i, mut j) = (0, 0);
    while i < wanted.len() && j < said.len() {
        if !wanted[i].is_empty() && wanted[i] == said[j] {
            matched[i] = true;
            i += 1;
            j += 1;
        } else if lengths[i + 1][j] >= lengths[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    matched
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard_flags(take: &ShadowTake) -> Vec<bool> {
        take.words.iter().map(|word| word.heard).collect()
    }

    #[test]
    fn a_perfect_take_hears_every_word_ignoring_case_and_punctuation() {
        let take = check_take("I kept track of it, mostly.", "i kept track of it mostly");
        assert_eq!((take.heard, take.total), (6, 6));
        assert!(heard_flags(&take).iter().all(|heard| *heard));
        assert_eq!(take.words[4].text, "it,");
    }

    #[test]
    fn a_missed_word_is_marked_and_the_rest_still_match() {
        let take = check_take("We shipped the fix yesterday.", "we shipped fix yesterday");
        assert_eq!(heard_flags(&take), [true, true, false, true, true]);
        assert_eq!((take.heard, take.total), (4, 5));
    }

    #[test]
    fn extra_spoken_words_do_not_hurt_and_a_wrong_order_costs_words() {
        let extra = check_take("It works fine.", "well it really works fine now");
        assert_eq!(extra.heard, 3);
        let swapped = check_take("one two three", "three two one");
        assert_eq!(swapped.heard, 1);
    }

    #[test]
    fn apostrophes_are_kept_and_curly_ones_match_straight_ones() {
        let take = check_take("I don't mind.", "I don\u{2019}t mind");
        assert_eq!(take.heard, 3);
    }

    #[test]
    fn an_empty_take_hears_nothing_and_a_dash_is_not_counted() {
        let take = check_take("Well \u{2014} okay.", "");
        assert_eq!((take.heard, take.total), (0, 2));
        assert_eq!(heard_flags(&take), [false, true, false]);
    }
}
