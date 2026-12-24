use crate::mistakes::domain::words::{sentence_words, tokens};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ExampleView {
    pub before: String,
    pub phrase: String,
    pub after: String,
}

struct Edges<'a> {
    lead: &'a str,
    trail: &'a str,
}

fn edges(word: &str) -> Edges<'_> {
    let start = word
        .char_indices()
        .find(|(_, ch)| ch.is_alphanumeric())
        .map_or(word.len(), |(index, _)| index);
    let end = word
        .char_indices()
        .rev()
        .find(|(_, ch)| ch.is_alphanumeric())
        .map_or(start, |(index, ch)| index + ch.len_utf8());
    Edges {
        lead: &word[..start],
        trail: &word[end.max(start)..],
    }
}

fn find_phrase(words: &[String], forms: &[String]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for form in forms {
        let wanted = tokens(form);
        if wanted.is_empty() || wanted.len() > words.len() {
            continue;
        }
        let found = words
            .windows(wanted.len())
            .position(|window| window == wanted.as_slice());
        if let Some(start) = found {
            let better = best.is_none_or(|(known, length)| {
                start < known || (start == known && wanted.len() > length)
            });
            if better {
                best = Some((start, wanted.len()));
            }
        }
    }
    best
}

fn spaced(words: &[&str]) -> String {
    words.join(" ")
}

pub fn split_around(text: &str, forms: &[String]) -> ExampleView {
    let words: Vec<&str> = text.split_whitespace().collect();
    let Some((start, length)) = find_phrase(&sentence_words(text), forms) else {
        return ExampleView {
            before: text.to_string(),
            phrase: String::new(),
            after: String::new(),
        };
    };
    let end = start + length;
    let first = edges(words[start]);
    let last = edges(words[end - 1]);
    let mut inside: Vec<&str> = words[start..end].to_vec();
    if let Some(head) = inside.first_mut() {
        *head = &head[first.lead.len()..];
    }
    if let Some(tail) = inside.last_mut() {
        *tail = &tail[..tail.len() - last.trail.len()];
    }
    let mut before = spaced(&words[..start]);
    if !before.is_empty() {
        before.push(' ');
    }
    before.push_str(first.lead);
    let mut after = last.trail.to_string();
    if end < words.len() {
        after.push(' ');
        after.push_str(&spaced(&words[end..]));
    }
    ExampleView {
        before,
        phrase: spaced(&inside),
        after,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn forms(values: &[&str]) -> Vec<String> {
        values.iter().map(ToString::to_string).collect()
    }

    fn parts(text: &str, values: &[&str]) -> (String, String, String) {
        let view = split_around(text, &forms(values));
        (view.before, view.phrase, view.after)
    }

    #[test]
    fn the_phrase_is_marked_inside_the_sentence() {
        assert_eq!(
            parts(
                "Her design really stood out at the meeting.",
                &["stand out", "stood out"]
            ),
            (
                "Her design really ".into(),
                "stood out".into(),
                " at the meeting.".into()
            )
        );
    }

    #[test]
    fn trailing_punctuation_goes_after_the_phrase() {
        assert_eq!(
            parts("Small teams need people who stand out.", &["stand out"]),
            (
                "Small teams need people who ".into(),
                "stand out".into(),
                ".".into()
            )
        );
    }

    #[test]
    fn a_phrase_at_the_start_has_no_before() {
        assert_eq!(
            parts("Stand out from the rest.", &["stand out"]),
            (String::new(), "Stand out".into(), " from the rest.".into())
        );
    }

    #[test]
    fn the_earliest_and_longest_form_wins() {
        assert_eq!(
            parts("They get by and get by well.", &["get by", "get by well"]),
            ("They ".into(), "get by".into(), " and get by well.".into())
        );
    }

    #[test]
    fn a_sentence_without_the_phrase_stays_whole() {
        assert_eq!(
            parts("Nothing here.", &["stand out"]),
            ("Nothing here.".into(), String::new(), String::new())
        );
    }

    #[test]
    fn the_pieces_join_back_into_the_sentence() {
        let text = "He said (stand out) twice.";
        let view = split_around(text, &forms(&["stand out"]));
        assert_eq!(view.phrase, "stand out");
        assert_eq!(
            format!("{}{}{}", view.before, view.phrase, view.after),
            text
        );
    }
}
