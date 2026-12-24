use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const MAX_CALQUE_WORDS: usize = 8;
pub const MAX_CALQUE_CHARS: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalqueSource {
    pub phrase: String,
    pub language: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Script {
    Cyrillic,
    Latin,
    NonLatin,
}

fn script_of(language: &str) -> Option<Script> {
    match language {
        "ru" | "uk" => Some(Script::Cyrillic),
        "de" | "fr" | "es" | "it" | "pt" => Some(Script::Latin),
        "ja" | "ko" | "zh-Hans" | "ar" => Some(Script::NonLatin),
        _ => None,
    }
}

fn is_cyrillic(ch: char) -> bool {
    ('\u{0400}'..='\u{052F}').contains(&ch)
}

fn is_latin(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ('\u{00C0}'..='\u{024F}').contains(&ch)
}

fn letters_fit(phrase: &str, script: Script) -> bool {
    let mut letters = phrase.chars().filter(|ch| ch.is_alphabetic()).peekable();
    letters.peek().is_some()
        && letters.all(|ch| match script {
            Script::Cyrillic => is_cyrillic(ch),
            Script::Latin => is_latin(ch),
            Script::NonLatin => !ch.is_ascii_alphabetic(),
        })
}

pub fn calque_source(raw: Option<&str>, language: &str) -> Option<CalqueSource> {
    let script = script_of(language)?;
    let phrase = raw?
        .trim()
        .trim_matches(|ch: char| matches!(ch, '"' | '\'' | '«' | '»' | '“' | '”' | '„'))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let words = phrase.split(' ').filter(|word| !word.is_empty()).count();
    let fits = (1..=MAX_CALQUE_WORDS).contains(&words)
        && phrase.chars().count() <= MAX_CALQUE_CHARS
        && !phrase.chars().any(char::is_control)
        && letters_fit(&phrase, script);
    fits.then(|| CalqueSource {
        phrase,
        language: language.to_string(),
    })
}

pub fn calque_instruction(language: &str) -> String {
    format!(
        "calque_source = only when the learner's wording is a word-for-word copy of a phrase in their native language (language code {language}), \
that phrase written in that language and its own script, one to {MAX_CALQUE_WORDS} words, at most {MAX_CALQUE_CHARS} characters \
(for example \"when we speak about\" copies the Russian \"когда речь идёт о\"); for every other mistake leave it out. \
It is the only text that is not in English."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(raw: &str, language: &str) -> Option<String> {
        calque_source(Some(raw), language).map(|source| source.phrase)
    }

    #[test]
    fn a_short_phrase_in_the_native_script_is_kept_with_its_language() {
        assert_eq!(
            calque_source(Some("  «когда  речь идёт о»  "), "ru"),
            Some(CalqueSource {
                phrase: "когда речь идёт о".into(),
                language: "ru".into(),
            })
        );
        assert_eq!(
            source("більша частина", "uk").as_deref(),
            Some("більша частина")
        );
        assert_eq!(
            source("die meiste Zeit", "de").as_deref(),
            Some("die meiste Zeit")
        );
        assert_eq!(source("大部分", "zh-Hans").as_deref(), Some("大部分"));
    }

    #[test]
    fn english_or_mixed_script_is_rejected() {
        assert_eq!(source("when we speak about", "ru"), None);
        assert_eq!(source("когда we speak", "ru"), None);
        assert_eq!(source("most part of", "ja"), None);
        assert_eq!(source("когда речь", "de"), None);
    }

    #[test]
    fn long_empty_or_unknown_language_sources_are_rejected() {
        assert_eq!(
            source("один два три четыре пять шесть семь восемь девять", "ru"),
            None
        );
        assert_eq!(source(&"а".repeat(MAX_CALQUE_CHARS + 1), "ru"), None);
        assert_eq!(source("  ", "ru"), None);
        assert_eq!(source("123", "ru"), None);
        assert_eq!(source("когда речь", "xx"), None);
        assert_eq!(calque_source(None, "ru"), None);
    }

    #[test]
    fn the_instruction_states_the_limits_the_validator_checks() {
        let instruction = calque_instruction("ru");
        assert!(instruction.contains("language code ru"));
        assert!(instruction.contains(&MAX_CALQUE_WORDS.to_string()));
        assert!(instruction.contains(&MAX_CALQUE_CHARS.to_string()));
    }
}
