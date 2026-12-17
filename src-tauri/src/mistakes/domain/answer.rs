use super::compounds::joined_compounds;
use crate::learning::recall::wording_observed;

const CONTRACTIONS: [(&str, &str); 9] = [
    ("won't", "will not"),
    ("can't", "can not"),
    ("cannot", "can not"),
    ("shan't", "shall not"),
    ("ain't", "is not"),
    ("let's", "let us"),
    ("gonna", "going to"),
    ("wanna", "want to"),
    ("gotta", "got to"),
];

const SUFFIXES: [(&str, &str); 5] = [
    ("n't", " not"),
    ("'re", " are"),
    ("'ve", " have"),
    ("'ll", " will"),
    ("'m", " am"),
];

fn expand_word(word: &str) -> String {
    if let Some((_, full)) = CONTRACTIONS.iter().find(|(short, _)| *short == word) {
        return (*full).to_string();
    }
    for (suffix, full) in SUFFIXES.iter() {
        if let Some(stem) = word.strip_suffix(suffix) {
            if !stem.is_empty() {
                return format!("{stem}{full}");
            }
        }
    }
    word.to_string()
}

pub fn normalize(text: &str) -> String {
    let lowered: String = text
        .chars()
        .filter(|ch| !matches!(ch, '-' | '\u{2010}' | '\u{2011}'))
        .map(|ch| match ch {
            '\u{2019}' | '\u{2018}' | '`' => '\'',
            '\u{2013}' | '\u{2014}' => ' ',
            other => other,
        })
        .flat_map(char::to_lowercase)
        .collect();
    let words: Vec<String> = lowered
        .split_whitespace()
        .map(|word| {
            word.chars()
                .filter(|ch| ch.is_alphanumeric() || *ch == '\'')
                .collect::<String>()
        })
        .map(|word| word.trim_matches('\'').to_string())
        .filter(|word| !word.is_empty())
        .map(|word| expand_word(&word))
        .collect();
    words
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn has_words(text: &str) -> bool {
    !normalize(text).is_empty()
}

fn comparable(left: &str, right: &str) -> (String, String) {
    let left = normalize(left);
    let right = normalize(right);
    let left: Vec<&str> = left.split_whitespace().collect();
    let right: Vec<&str> = right.split_whitespace().collect();
    (
        joined_compounds(&left, &right).join(" "),
        joined_compounds(&right, &left).join(" "),
    )
}

pub fn same_sentence(left: &str, right: &str) -> bool {
    let (left, right) = comparable(left, right);
    !left.is_empty() && left == right
}

pub fn said_in_order(corrected: &str, spoken: &str) -> bool {
    let (corrected, spoken) = comparable(corrected, spoken);
    wording_observed(&corrected, &spoken)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_punctuation_and_spacing_do_not_matter() {
        assert_eq!(
            normalize("  I   HAVE worked, there! "),
            "i have worked there"
        );
        assert_eq!(normalize("Well-known..."), "wellknown");
        assert_eq!(normalize("now \u{2013} later"), "now later");
    }

    #[test]
    fn common_contractions_are_expanded_on_both_sides() {
        assert!(same_sentence("I don't know", "I do not know"));
        assert!(same_sentence("I don\u{2019}t know", "i do not know."));
        assert!(same_sentence("We've finished", "We have finished"));
        assert!(same_sentence("They're late", "They are late"));
        assert!(same_sentence("I'll go", "I will go"));
        assert!(same_sentence("I'm here", "I am here"));
        assert!(same_sentence("I can't go", "I cannot go"));
        assert!(same_sentence("I won't go", "I will not go"));
        assert!(same_sentence("Let's go", "Let us go"));
    }

    const FRONTEND: &str =
        "people who work as frontend developers are now less important than full stack developers";

    #[test]
    fn hyphenated_spaced_and_joined_compounds_are_the_same_word() {
        assert!(same_sentence(
            FRONTEND,
            "People who work as front-end developers are now less important than full-stack developers."
        ));
        assert!(same_sentence("front end developers", "frontend developers"));
        assert!(same_sentence("full-stack work", "full stack work"));
        assert!(same_sentence("I set up the server", "I setup the server"));
        assert!(same_sentence("Send an e-mail", "send an email"));
        assert!(same_sentence(
            "a state-of-the-art tool",
            "a state of the art tool"
        ));
    }

    #[test]
    fn compounds_do_not_make_other_words_equal() {
        assert!(!same_sentence("I live apart", "I live a part"));
        assert!(!same_sentence("frontend developers", "front developers"));
        assert!(!same_sentence("set up", "setup up"));
    }

    #[test]
    fn spoken_compounds_match_in_any_spelling() {
        assert!(said_in_order(
            FRONTEND,
            "people who work as front-end developers are now less important than full-stack developers"
        ));
        assert!(said_in_order(
            "I set up an e-mail account.",
            "so I setup an email account yesterday"
        ));
        assert!(said_in_order(
            "full stack developers",
            "full-stack developers"
        ));
        assert!(!said_in_order("full stack developers", "stack developers"));
    }

    #[test]
    fn different_words_are_different_sentences() {
        assert!(!same_sentence("I have worked there", "I worked there"));
        assert!(!same_sentence("It's mine", "Its mine"));
        assert!(!same_sentence("", ""));
    }

    #[test]
    fn punctuation_alone_has_no_words() {
        assert!(!has_words("-"));
        assert!(!has_words(" \u{2013} ... "));
        assert!(!has_words(""));
        assert!(has_words("I"));
        assert!(has_words("42"));
    }

    #[test]
    fn spoken_wording_must_come_in_order_as_whole_words() {
        assert!(said_in_order(
            "I have worked there.",
            "well, I have worked there for years"
        ));
        assert!(said_in_order("I don't know.", "I do not know"));
        assert!(!said_in_order(
            "I have worked there.",
            "there I have worked"
        ));
        assert!(!said_in_order("I have worked there.", "I worked there"));
    }
}
