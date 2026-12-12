use super::{AnswerGap, AnswerPhrase};
use crate::mistakes::tokens;

pub const MAX_GAPS: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GapSpot {
    pub gap: AnswerGap,
    pub answer: String,
    pub wordings: Vec<String>,
}

struct Word {
    start: usize,
    end: usize,
    normal: String,
}

pub fn find_gaps(sentences: &[String], phrases: &[AnswerPhrase]) -> Vec<GapSpot> {
    let words: Vec<Vec<Word>> = sentences
        .iter()
        .map(|sentence| words_of(sentence))
        .collect();
    let mut taken = vec![false; sentences.len()];
    let mut spots: Vec<GapSpot> = Vec::new();
    for entry in phrases {
        let wordings: Vec<String> = std::iter::once(&entry.phrase)
            .chain(&entry.forms)
            .cloned()
            .collect();
        let found = sentences
            .iter()
            .enumerate()
            .find_map(|(position, sentence)| {
                if taken[position] {
                    return None;
                }
                span_in(&words[position], &wordings).map(|span| (position, sentence, span))
            });
        let Some((position, sentence, (start, end))) = found else {
            continue;
        };
        taken[position] = true;
        spots.push(GapSpot {
            gap: AnswerGap {
                sentence: u32::try_from(position).unwrap_or(u32::MAX),
                before: sentence[..start].to_string(),
                after: sentence[end..].to_string(),
                phrase: entry.phrase.clone(),
            },
            answer: sentence[start..end].to_string(),
            wordings,
        });
    }
    spots.sort_by_key(|spot| spot.gap.sentence);
    spots.truncate(MAX_GAPS);
    spots
}

pub fn is_same_wording(typed: &str, wordings: &[String]) -> bool {
    let typed = without_articles(typed);
    !typed.is_empty()
        && wordings
            .iter()
            .any(|wording| without_articles(wording) == typed)
}

fn without_articles(text: &str) -> Vec<String> {
    tokens(text)
        .into_iter()
        .filter(|word| !matches!(word.as_str(), "a" | "an" | "the"))
        .collect()
}

fn words_of(sentence: &str) -> Vec<Word> {
    let mut words = Vec::new();
    let mut open: Option<usize> = None;
    let close = |start: usize, end: usize, words: &mut Vec<Word>| {
        let raw = &sentence[start..end];
        let lead = raw.len()
            - raw
                .trim_start_matches(|ch: char| !ch.is_alphanumeric())
                .len();
        let core = raw.trim_matches(|ch: char| !ch.is_alphanumeric());
        words.push(Word {
            start: start + lead,
            end: start + lead + core.len(),
            normal: tokens(core).join(""),
        });
    };
    for (index, ch) in sentence.char_indices() {
        match (ch.is_whitespace(), open) {
            (true, Some(start)) => {
                close(start, index, &mut words);
                open = None;
            }
            (false, None) => open = Some(index),
            _ => {}
        }
    }
    if let Some(start) = open {
        close(start, sentence.len(), &mut words);
    }
    words.retain(|word| !word.normal.is_empty());
    words
}

fn span_in(words: &[Word], wordings: &[String]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for wording in wordings {
        let wanted = tokens(wording);
        if wanted.is_empty() || wanted.len() > words.len() {
            continue;
        }
        let hit = words.windows(wanted.len()).position(|window| {
            window
                .iter()
                .zip(&wanted)
                .all(|(word, want)| word.normal == *want)
        });
        let Some(from) = hit else { continue };
        let span = (words[from].start, words[from + wanted.len() - 1].end);
        let better =
            best.is_none_or(|(start, end)| span.0 < start || (span.0 == start && span.1 > end));
        if better {
            best = Some(span);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phrase(phrase: &str, forms: &[&str]) -> AnswerPhrase {
        AnswerPhrase {
            phrase: phrase.into(),
            forms: forms.iter().map(|form| (*form).to_string()).collect(),
        }
    }

    fn sentences(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_string()).collect()
    }

    #[test]
    fn a_gap_is_cut_around_the_form_found_and_names_the_dictionary_phrase() {
        let spots = find_gaps(
            &sentences(&["Last week I Kept Track of every task, honestly."]),
            &[phrase("keep track of", &["kept track of"])],
        );
        assert_eq!(spots.len(), 1);
        assert_eq!(spots[0].gap.before, "Last week I ");
        assert_eq!(spots[0].gap.after, " every task, honestly.");
        assert_eq!(spots[0].gap.phrase, "keep track of");
        assert_eq!(spots[0].answer, "Kept Track of");
    }

    #[test]
    fn punctuation_around_the_match_stays_outside_the_gap() {
        let spots = find_gaps(
            &sentences(&["Honestly, (stand out), please."]),
            &[phrase("stand out", &[])],
        );
        assert_eq!(spots[0].gap.before, "Honestly, (");
        assert_eq!(spots[0].gap.after, "), please.");
        assert_eq!(spots[0].answer, "stand out");
    }

    #[test]
    fn only_whole_words_match() {
        let spots = find_gaps(
            &sentences(&["It was outstanding work."]),
            &[phrase("stand out", &[])],
        );
        assert!(spots.is_empty());
        let spots = find_gaps(
            &sentences(&["The standout was fine."]),
            &[phrase("out", &[])],
        );
        assert!(spots.is_empty());
    }

    #[test]
    fn a_taken_sentence_leaves_the_next_phrase_without_a_gap_and_four_is_the_most() {
        let answer = sentences(&[
            "B one and A one.",
            "A two.",
            "C three.",
            "D four.",
            "E five.",
            "F six.",
        ]);
        let phrases = [
            phrase("A", &[]),
            phrase("B", &[]),
            phrase("C", &[]),
            phrase("D", &[]),
            phrase("E", &[]),
            phrase("F", &[]),
        ];
        let spots = find_gaps(&answer, &phrases);
        let order: Vec<(u32, &str)> = spots
            .iter()
            .map(|spot| (spot.gap.sentence, spot.gap.phrase.as_str()))
            .collect();
        assert_eq!(order, [(0, "A"), (2, "C"), (3, "D"), (4, "E")]);
    }

    #[test]
    fn a_phrase_that_is_not_in_the_answer_has_no_gap() {
        assert!(find_gaps(&sentences(&["Nothing here."]), &[phrase("keep up", &[])]).is_empty());
    }

    #[test]
    fn the_check_ignores_case_punctuation_spaces_and_articles() {
        let wordings = vec!["take the lead".to_string(), "took the lead".to_string()];
        assert!(is_same_wording("  Take   lead. ", &wordings));
        assert!(is_same_wording("took a lead", &wordings));
        assert!(!is_same_wording("take over", &wordings));
        assert!(!is_same_wording("  ", &wordings));
    }
}
