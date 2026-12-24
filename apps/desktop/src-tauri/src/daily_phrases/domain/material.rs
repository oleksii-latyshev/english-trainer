use crate::mistakes::domain::words::{contains_wording, tokens};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

const MAX_BUILD_WORDS: usize = 12;
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum PhraseSource {
    WordGap,
    Calque,
    PlainWord,
    LinkingWord,
    Upgrade,
    Debrief,
    Topic,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PhraseGap {
    pub before: String,
    pub answer: String,
    pub after: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PhraseMaterial {
    pub phrase: String,
    pub source: PhraseSource,
    pub source_note: Option<String>,
    pub said: Option<String>,
    pub better: Option<String>,
    pub meaning: String,
    pub when: Option<String>,
    pub not_when: Option<String>,
    pub pattern: Option<String>,
    pub collocations: Vec<String>,
    pub examples: Vec<String>,
    pub forms: Vec<String>,
    pub build_sentence: String,
    pub build_words: Vec<String>,
    #[serde(default)]
    pub build_accepted: Vec<String>,
    #[serde(default)]
    pub build_distractors: Vec<String>,
    pub gap: PhraseGap,
    pub hint: String,
    pub question: String,
    pub session_id: Option<u64>,
}

impl PhraseMaterial {
    pub fn finish(mut self) -> Self {
        if self.build_sentence.is_empty() {
            self.build_sentence = build_sentence_of(&self.examples);
            self.build_accepted = vec![self.build_sentence.clone()];
            self.build_distractors = Vec::new();
        }
        let tiles: Vec<String> = display_words(&self.build_sentence)
            .into_iter()
            .chain(self.build_distractors.iter().cloned())
            .collect();
        self.build_words = shuffled(&tiles, &self.build_sentence);
        self.hint = hint_of(&self.gap.answer);
        self
    }

    pub fn accepted_builds(&self) -> &[String] {
        if self.build_accepted.is_empty() {
            std::slice::from_ref(&self.build_sentence)
        } else {
            &self.build_accepted
        }
    }

    pub fn uses_a_form(&self, text: &str) -> bool {
        self.forms.iter().any(|form| contains_wording(text, form))
    }
}

fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

fn build_sentence_of(examples: &[String]) -> String {
    examples
        .iter()
        .filter(|example| word_count(example) <= MAX_BUILD_WORDS)
        .min_by_key(|example| word_count(example))
        .or_else(|| examples.first())
        .cloned()
        .unwrap_or_default()
}

pub fn display_words(sentence: &str) -> Vec<String> {
    sentence
        .split_whitespace()
        .map(|word| {
            word.chars()
                .map(|ch| if ch == '\u{2019}' { '\'' } else { ch })
                .filter(|ch| ch.is_alphanumeric() || *ch == '\'')
                .collect::<String>()
                .trim_matches('\'')
                .to_string()
        })
        .filter(|word| !word.is_empty())
        .collect()
}

fn seed_of(text: &str) -> u64 {
    text.bytes().fold(FNV_OFFSET, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
    })
}

fn next_random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn same_order(left: &[String], right: &[String]) -> bool {
    left.iter()
        .map(|word| word.to_lowercase())
        .eq(right.iter().map(|word| word.to_lowercase()))
}

pub fn shuffled(words: &[String], seed_text: &str) -> Vec<String> {
    let mut order = words.to_vec();
    let mut state = seed_of(seed_text) | 1;
    for index in (1..order.len()).rev() {
        let pick = usize::try_from(next_random(&mut state) % (index as u64 + 1)).unwrap_or(0);
        order.swap(index, pick);
    }
    for _ in 0..order.len() {
        if order.len() < 2 || !same_order(&order, words) {
            break;
        }
        order.rotate_left(1);
    }
    order
}

pub fn hint_of(answer: &str) -> String {
    answer
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .map(|first| format!("{first}\u{2026}"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn gap_around(sentence: &str, phrase: &str) -> Option<PhraseGap> {
    let sentence = sentence.trim();
    let wanted = tokens(phrase);
    if wanted.is_empty() {
        return None;
    }
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut start = None;
    for (index, ch) in sentence.char_indices() {
        match (ch.is_whitespace(), start) {
            (true, Some(from)) => {
                spans.push((from, index));
                start = None;
            }
            (false, None) => start = Some(index),
            _ => {}
        }
    }
    if let Some(from) = start {
        spans.push((from, sentence.len()));
    }
    let words: Vec<(usize, usize, String)> = spans
        .into_iter()
        .filter_map(|(from, to)| {
            tokens(&sentence[from..to])
                .into_iter()
                .next()
                .map(|token| (from, to, token))
        })
        .collect();
    let at = words
        .windows(wanted.len())
        .position(|window| window.iter().map(|(_, _, token)| token).eq(wanted.iter()))?;
    let raw_from = words[at].0;
    let raw_to = words[at + wanted.len() - 1].1;
    let raw = &sentence[raw_from..raw_to];
    let answer = raw.trim_matches(|ch: char| !ch.is_alphanumeric());
    let lead = raw.len()
        - raw
            .trim_start_matches(|ch: char| !ch.is_alphanumeric())
            .len();
    let from = raw_from + lead;
    let to = from + answer.len();
    let gap = PhraseGap {
        before: sentence[..from].to_string(),
        answer: answer.to_string(),
        after: sentence[to..].to_string(),
    };
    let has_words = |text: &str| text.chars().any(char::is_alphanumeric);
    (has_words(&gap.before) || has_words(&gap.after)).then_some(gap)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn material_stored_before_the_build_block_still_parses() {
        let stored = r#"{"phrase":"stand out","source":"topic","source_note":null,"said":null,"better":null,"meaning":"m","when":null,"not_when":null,"pattern":null,"collocations":[],"examples":["We stand out."],"forms":["stand out"],"build_sentence":"We stand out.","build_words":["out","We","stand"],"gap":{"before":"We ","answer":"stand out","after":"."},"hint":"s\u2026 o\u2026","question":"q?","session_id":null}"#;
        let material: PhraseMaterial = serde_json::from_str(stored).expect("parses");
        assert_eq!(material.build_sentence, "We stand out.");
        assert!(material.build_accepted.is_empty());
        assert!(material.build_distractors.is_empty());
    }

    #[test]
    fn display_words_drop_punctuation_and_keep_case_and_apostrophes() {
        assert_eq!(
            display_words("It's hard to keep track of all these emails."),
            ["It's", "hard", "to", "keep", "track", "of", "all", "these", "emails"]
        );
    }

    #[test]
    fn the_shuffle_is_deterministic_and_differs_from_the_sentence() {
        let words = display_words("We will roll out a fix for the login problem tonight.");
        let first = shuffled(&words, "same");
        assert_eq!(first, shuffled(&words, "same"));
        assert_ne!(first, words);
        let mut sorted_first = first.clone();
        sorted_first.sort();
        let mut sorted_words = words.clone();
        sorted_words.sort();
        assert_eq!(sorted_first, sorted_words);
    }

    #[test]
    fn two_words_always_swap_and_one_word_stays() {
        assert_eq!(shuffled(&strings(&["Well", "done"]), "x"), ["done", "Well"]);
        assert_eq!(shuffled(&strings(&["Thanks"]), "x"), ["Thanks"]);
    }

    #[test]
    fn the_shortest_example_of_at_most_twelve_words_is_the_build_sentence() {
        let examples = strings(&[
            "This sentence is much too long to build because it has more than twelve words in it.",
            "We keep track of the bugs we fix every week.",
            "I keep track of tasks.",
        ]);
        assert_eq!(build_sentence_of(&examples), "I keep track of tasks.");
    }

    #[test]
    fn a_long_only_example_is_used_when_nothing_is_short_enough() {
        let long = "This sentence is much too long to build because it has more than twelve words.";
        assert_eq!(build_sentence_of(&strings(&[long])), long);
        assert_eq!(build_sentence_of(&[]), "");
    }

    #[test]
    fn the_hint_is_the_first_letters_of_each_word() {
        assert_eq!(hint_of("keep busy"), "k\u{2026} b\u{2026}");
    }

    #[test]
    fn the_gap_splits_the_sentence_around_the_phrase() {
        let gap = gap_around("We will roll out a fix tonight.", "roll out a fix").unwrap();
        assert_eq!(gap.before, "We will ");
        assert_eq!(gap.answer, "roll out a fix");
        assert_eq!(gap.after, " tonight.");
    }

    #[test]
    fn trailing_punctuation_stays_outside_the_answer() {
        let gap = gap_around("Her design really did stand out.", "Stand out").unwrap();
        assert_eq!(gap.answer, "stand out");
        assert_eq!(gap.after, ".");
        assert_eq!(
            format!("{}{}{}", gap.before, gap.answer, gap.after),
            "Her design really did stand out."
        );
    }

    #[test]
    fn a_phrase_that_is_not_in_the_sentence_or_is_all_of_it_has_no_gap() {
        assert_eq!(gap_around("Nothing here.", "stand out"), None);
        assert_eq!(gap_around("stand out", "stand out"), None);
        assert_eq!(gap_around("anything", ""), None);
    }
}
