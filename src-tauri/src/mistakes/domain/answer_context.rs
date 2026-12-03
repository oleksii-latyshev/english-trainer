use super::words::tokens;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AnswerContext {
    pub before: String,
    pub after: String,
}

struct Span {
    start: usize,
    end: usize,
    word: String,
}

fn spans_of(text: &str) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut start: Option<usize> = None;
    let mut push = |from: usize, to: usize| {
        let chunk = &text[from..to];
        let core_start = chunk.find(|ch: char| ch.is_alphanumeric());
        let core_end = chunk
            .rfind(|ch: char| ch.is_alphanumeric())
            .map(|index| index + chunk[index..].chars().next().map_or(1, char::len_utf8));
        if let (Some(core_start), Some(core_end)) = (core_start, core_end) {
            let core = &chunk[core_start..core_end];
            if let Some(word) = tokens(core).into_iter().next() {
                spans.push(Span {
                    start: from + core_start,
                    end: from + core_end,
                    word,
                });
            }
        }
    };
    for (index, ch) in text.char_indices() {
        match (ch.is_whitespace(), start) {
            (true, Some(from)) => {
                push(from, index);
                start = None;
            }
            (false, None) => start = Some(index),
            _ => {}
        }
    }
    if let Some(from) = start {
        push(from, text.len());
    }
    spans
}

fn ends_sentence(text: &str, index: usize, ch: char) -> bool {
    matches!(ch, '.' | '!' | '?')
        && text[index + ch.len_utf8()..]
            .chars()
            .next()
            .is_none_or(char::is_whitespace)
}

fn sentence_start(text: &str, before: usize) -> usize {
    let boundary = text[..before]
        .char_indices()
        .rfind(|(index, ch)| ends_sentence(text, *index, *ch))
        .map_or(0, |(index, ch)| index + ch.len_utf8());
    let rest = &text[boundary..];
    boundary + rest.len() - rest.trim_start().len()
}

fn sentence_end(text: &str, from: usize) -> usize {
    text[from..]
        .char_indices()
        .find(|(index, ch)| ends_sentence(text, from + index, *ch))
        .map_or(text.len(), |(index, ch)| from + index + ch.len_utf8())
}

pub fn context_of(answer: &str, said: &str) -> Option<AnswerContext> {
    let wanted = tokens(said);
    if wanted.is_empty() {
        return None;
    }
    let spans = spans_of(answer);
    let words: Vec<&str> = spans.iter().map(|span| span.word.as_str()).collect();
    let wanted: Vec<&str> = wanted.iter().map(String::as_str).collect();
    let at = words
        .windows(wanted.len())
        .position(|window| window == wanted.as_slice())?;
    let from = spans[at].start;
    let to = spans[at + wanted.len() - 1].end;
    let start = sentence_start(answer, from);
    let before = answer[start..from].trim().to_string();
    let after = answer[to..sentence_end(answer, to)].trim().to_string();
    let has_text = |text: &str| text.chars().any(char::is_alphanumeric);
    (has_text(&before) || has_text(&after)).then_some(AnswerContext { before, after })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sentence_around_the_fragment_is_split_at_the_fragment() {
        let answer = "Yesterday was fine. I want to spend more time to create things, but I am busy. Thanks.";
        let context = context_of(answer, "spend more time to create").unwrap();
        assert_eq!(context.before, "I want to");
        assert_eq!(context.after, "things, but I am busy.");
    }

    #[test]
    fn matching_ignores_case_and_punctuation() {
        let context = context_of("Well, I WAS there since May!", "I was there since may").unwrap();
        assert_eq!(context.before, "Well,");
        assert_eq!(context.after, "!");
    }

    #[test]
    fn a_fragment_in_the_first_sentence_has_no_earlier_text() {
        let context = context_of("I goed home. It was late.", "I goed").unwrap();
        assert_eq!(context.before, "");
        assert_eq!(context.after, "home.");
    }

    #[test]
    fn a_fragment_that_is_not_in_the_answer_has_no_context() {
        assert_eq!(context_of("I went home.", "I goed home"), None);
        assert_eq!(context_of("I went home.", ""), None);
    }

    #[test]
    fn a_fragment_that_is_the_whole_sentence_has_no_context() {
        assert_eq!(context_of("I goed home.", "I goed home"), None);
    }

    #[test]
    fn the_fragment_must_match_whole_words() {
        assert_eq!(context_of("I am not going there", "no going"), None);
    }
}
