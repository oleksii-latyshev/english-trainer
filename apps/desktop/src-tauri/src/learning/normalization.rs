use crate::providers::FocusCategory;

pub fn normalize_phrase(text: &str) -> String {
    let mut words = Vec::new();
    for token in text.split(|c: char| !c.is_alphanumeric() && c != '\'') {
        let cleaned = token.trim_matches('\'').to_lowercase();
        if !cleaned.is_empty() {
            words.push(cleaned);
        }
    }
    words.join(" ")
}

pub struct WordSpan {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

const APOSTROPHES: [char; 2] = ['\'', '\u{2019}'];

pub fn word_spans(text: &str) -> Vec<WordSpan> {
    let is_word = |c: char| c.is_alphanumeric() || APOSTROPHES.contains(&c);
    let mut spans = Vec::new();
    let mut start = None;
    for (index, c) in text
        .char_indices()
        .chain(std::iter::once((text.len(), ' ')))
    {
        match (start, is_word(c)) {
            (None, true) => start = Some(index),
            (Some(from), false) => {
                start = None;
                let raw = &text[from..index];
                let trimmed = raw.trim_matches(APOSTROPHES);
                if !trimmed.is_empty() {
                    let begin = from + raw.len() - raw.trim_start_matches(APOSTROPHES).len();
                    spans.push(WordSpan {
                        start: begin,
                        end: begin + trimmed.len(),
                        text: trimmed.replace('\u{2019}', "'").to_lowercase(),
                    });
                }
            }
            _ => {}
        }
    }
    spans
}

pub fn contains_phrase(haystack: &str, needle: &str) -> bool {
    let needle = normalize_phrase(needle);
    !needle.is_empty()
        && format!(" {} ", normalize_phrase(haystack)).contains(&format!(" {needle} "))
}

pub fn mistake_normalized_key(category: &FocusCategory, corrected: &str) -> String {
    let category_name = match category {
        FocusCategory::Grammar => "grammar",
        FocusCategory::Vocabulary => "vocabulary",
        FocusCategory::Coherence => "coherence",
        FocusCategory::Interaction => "interaction",
    };
    let normalized = normalize_phrase(corrected);
    format!("{category_name}:{normalized}")
}
