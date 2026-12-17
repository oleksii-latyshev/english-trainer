use super::{ShadowTake, ShadowWord};
use crate::mistakes::{compound_runs, joined_compounds, normalize};

struct Piece {
    text: String,
    shown: Vec<usize>,
}

fn shown_pieces(shown: &[&str], said: &[&str]) -> Vec<Piece> {
    let tokens: Vec<(String, usize)> = shown
        .iter()
        .enumerate()
        .flat_map(|(position, word)| {
            normalize(word)
                .split_whitespace()
                .map(|token| (token.to_string(), position))
                .collect::<Vec<_>>()
        })
        .collect();
    let texts: Vec<&str> = tokens.iter().map(|(text, _)| text.as_str()).collect();
    let mut start = 0;
    compound_runs(&texts, said)
        .into_iter()
        .map(|run| {
            let pieces = &tokens[start..start + run];
            start += run;
            Piece {
                text: pieces.iter().map(|(text, _)| text.as_str()).collect(),
                shown: pieces.iter().map(|(_, position)| *position).collect(),
            }
        })
        .collect()
}

pub fn check_take(sentence: &str, transcript: &str) -> ShadowTake {
    let shown: Vec<&str> = sentence.split_whitespace().collect();
    let normalized_shown = normalize(sentence);
    let shown_tokens: Vec<&str> = normalized_shown.split_whitespace().collect();
    let normalized_said = normalize(transcript);
    let said_tokens: Vec<&str> = normalized_said.split_whitespace().collect();
    let said = joined_compounds(&said_tokens, &shown_tokens);
    let pieces = shown_pieces(&shown, &said_tokens);
    let wanted: Vec<&str> = pieces.iter().map(|piece| piece.text.as_str()).collect();
    let matched = matched_positions(&wanted, &said);
    let mut counted = vec![false; shown.len()];
    let mut missed = vec![false; shown.len()];
    for (piece, is_matched) in pieces.iter().zip(matched) {
        for position in &piece.shown {
            counted[*position] = true;
            missed[*position] |= !is_matched;
        }
    }
    let words: Vec<ShadowWord> = shown
        .iter()
        .enumerate()
        .map(|(position, text)| ShadowWord {
            text: (*text).to_string(),
            heard: !missed[position],
        })
        .collect();
    let total = counted.iter().filter(|counted| **counted).count();
    let heard = (0..shown.len())
        .filter(|position| counted[*position] && !missed[*position])
        .count();
    ShadowTake {
        words,
        heard: u32::try_from(heard).unwrap_or(u32::MAX),
        total: u32::try_from(total).unwrap_or(u32::MAX),
    }
}

fn matched_positions<A: AsRef<str>>(wanted: &[&str], said: &[A]) -> Vec<bool> {
    let mut lengths = vec![vec![0usize; said.len() + 1]; wanted.len() + 1];
    for i in (0..wanted.len()).rev() {
        for j in (0..said.len()).rev() {
            lengths[i][j] = if wanted[i] == said[j].as_ref() {
                lengths[i + 1][j + 1] + 1
            } else {
                lengths[i + 1][j].max(lengths[i][j + 1])
            };
        }
    }
    let mut matched = vec![false; wanted.len()];
    let (mut i, mut j) = (0, 0);
    while i < wanted.len() && j < said.len() {
        if wanted[i] == said[j].as_ref() {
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

    #[test]
    fn contractions_match_their_full_form_either_way() {
        let take = check_take("I'm sure it won't break.", "I am sure it will not break");
        assert_eq!((take.heard, take.total), (5, 5));
        let full = check_take("I am sure.", "I'm sure");
        assert_eq!((full.heard, full.total), (3, 3));
    }

    #[test]
    fn hyphenated_spaced_and_joined_compounds_count_as_the_same_word() {
        let take = check_take("I do front-end work.", "I do front end work");
        assert_eq!((take.heard, take.total), (4, 4));
        let spaced = check_take("I do front end work.", "I do frontend work");
        assert_eq!((spaced.heard, spaced.total), (5, 5));
    }

    #[test]
    fn a_contraction_counts_as_one_shown_word_and_misses_as_one() {
        let take = check_take("I'm here.", "here");
        assert_eq!(heard_flags(&take), [false, true]);
        assert_eq!((take.heard, take.total), (1, 2));
    }
}
