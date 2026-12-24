const MIN_PART_WORDS: usize = 20;
const MAX_PARTS: usize = 4;

fn ends_sentence(token: &str) -> bool {
    token
        .trim_end_matches(['"', '\'', ')', '\u{201d}'])
        .ends_with(['.', '!', '?'])
}

fn sentences(text: &str) -> Vec<Vec<&str>> {
    let mut sentences = Vec::new();
    for line in text.lines() {
        let mut current = Vec::new();
        for token in line.split_whitespace() {
            current.push(token);
            if ends_sentence(token) {
                sentences.push(std::mem::take(&mut current));
            }
        }
        if !current.is_empty() {
            sentences.push(current);
        }
    }
    sentences
}

pub fn split_into_parts(text: &str) -> Vec<String> {
    let sentences = sentences(text);
    let total: usize = sentences.iter().map(Vec::len).sum();
    let limit = MIN_PART_WORDS.max(total.div_ceil(MAX_PARTS));
    let mut parts: Vec<Vec<&str>> = Vec::new();
    for sentence in sentences {
        match parts.last_mut() {
            Some(last) if last.len() + sentence.len() <= limit => last.extend(sentence),
            _ => parts.push(sentence),
        }
    }
    while parts.len() > MAX_PARTS {
        if let Some(tail) = parts.pop() {
            if let Some(last) = parts.last_mut() {
                last.extend(tail);
            }
        }
    }
    parts.into_iter().map(|words| words.join(" ")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(count: usize) -> String {
        vec!["word"; count].join(" ")
    }

    #[test]
    fn short_text_is_one_part() {
        let parts = split_into_parts("Hi Maria. I would rather not ship it today.");
        assert_eq!(parts, ["Hi Maria. I would rather not ship it today."]);
    }

    #[test]
    fn sentences_are_grouped_up_to_about_twenty_words() {
        let text = format!("{}. {}. {}.", words(12), words(12), words(12));
        let parts = split_into_parts(&text);
        assert_eq!(parts.len(), 3);
        assert!(parts
            .iter()
            .all(|part| part.split_whitespace().count() == 12));
    }

    #[test]
    fn there_are_at_most_four_parts_and_no_words_are_lost() {
        let text = (0..10)
            .map(|_| format!("{}.", words(15)))
            .collect::<Vec<_>>()
            .join(" ");
        let parts = split_into_parts(&text);
        assert!(parts.len() <= 4);
        let count: usize = parts
            .iter()
            .map(|part| part.split_whitespace().count())
            .sum();
        assert_eq!(count, 150);
    }

    #[test]
    fn a_line_break_ends_a_sentence() {
        let parts = split_into_parts("Yesterday: fixed the CI job\nToday: tests\nBlockers: none");
        assert_eq!(parts.len(), 1);
        let long = format!("{}\n{}", words(15), words(15));
        assert_eq!(split_into_parts(&long).len(), 2);
    }

    #[test]
    fn empty_text_has_no_parts() {
        assert!(split_into_parts("  \n ").is_empty());
    }
}
