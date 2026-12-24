use super::status::EntryStatus;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

const MAX_TEXT_UNITS: usize = 2_000;
const MAX_TEXT_PARTS: usize = 100;
const MAX_TITLE_CHARS: usize = 100;
const MAX_LISTED_CORRECTIONS: usize = 5;
const APP_NAME: &str = "English Trainer";

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExportData {
    pub talks: Vec<TalkExport>,
    pub mistakes: Vec<MistakeExport>,
    pub phrases: Vec<PhraseExport>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TalkExport {
    pub session_id: u64,
    pub topic: String,
    pub date: String,
    pub mode: &'static str,
    pub minutes: f64,
    pub words_per_minute: Option<u32>,
    pub answers: u32,
    pub corrections: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MistakeExport {
    pub normalized_key: String,
    pub said: String,
    pub better: String,
    pub why: String,
    pub question: String,
    pub answer: String,
    pub rule_title: Option<&'static str>,
    pub category: String,
    pub status: EntryStatus,
    pub step: i64,
    pub times_seen: i64,
    pub last_seen: Option<String>,
    pub next_review: Option<String>,
    pub session_id: Option<u64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PhraseExport {
    pub normalized_phrase: String,
    pub phrase: String,
    pub meaning: String,
    pub example: String,
    pub status: EntryStatus,
    pub next_review: Option<String>,
    pub added: Option<String>,
    pub session_id: Option<u64>,
}

fn hex_digest(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn fingerprint(content: &str) -> String {
    hex_digest(content)
}

pub fn mistake_key(normalized_key: &str) -> String {
    hex_digest(&format!("mistake:{normalized_key}"))
}

pub fn phrase_key(normalized_phrase: &str) -> String {
    hex_digest(&format!("phrase:{normalized_phrase}"))
}

pub fn talk_key(installation_id: &str, session_id: u64) -> String {
    hex_digest(&format!("talk:{installation_id}:{session_id}"))
}

fn text_parts(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut part = String::new();
    let mut units = 0;
    for character in text.chars() {
        if units + character.len_utf16() > MAX_TEXT_UNITS {
            parts.push(std::mem::take(&mut part));
            units = 0;
            if parts.len() == MAX_TEXT_PARTS {
                return parts;
            }
        }
        units += character.len_utf16();
        part.push(character);
    }
    if !part.is_empty() {
        parts.push(part);
    }
    parts
}

fn rich(text: &str) -> Vec<Value> {
    text_parts(text)
        .into_iter()
        .map(|content| json!({"text": {"content": content}}))
        .collect()
}

fn text(value: &str) -> Value {
    json!({ "rich_text": rich(value) })
}

fn title(value: &str) -> Value {
    let shortened = if value.chars().count() > MAX_TITLE_CHARS {
        let head: String = value.chars().take(MAX_TITLE_CHARS - 1).collect();
        format!("{}…", head.trim_end())
    } else {
        value.to_owned()
    };
    json!({ "title": rich(&shortened) })
}

fn select(value: Option<&str>) -> Value {
    json!({ "select": value.map(|name| json!({ "name": name })) })
}

fn date(value: Option<&str>) -> Value {
    json!({ "date": value.map(|start| json!({ "start": start })) })
}

fn number(value: Option<f64>) -> Value {
    json!({ "number": value })
}

fn whole(value: i64) -> Value {
    json!({ "number": value })
}

fn relation(page_id: Option<&str>) -> Value {
    let pages: Vec<Value> = page_id.into_iter().map(|id| json!({ "id": id })).collect();
    json!({ "relation": pages })
}

fn object(columns: Vec<(&str, Value)>) -> Value {
    Value::Object(
        columns
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect::<Map<_, _>>(),
    )
}

pub fn talk_properties(talk: &TalkExport, key: &str) -> Value {
    let corrections = talk
        .corrections
        .iter()
        .take(MAX_LISTED_CORRECTIONS)
        .map(|(said, better)| format!("{said} → {better}"))
        .collect::<Vec<_>>()
        .join("\n");
    object(vec![
        ("Name", title(&format!("{} · {}", talk.topic, talk.date))),
        ("Date", date(Some(&talk.date))),
        ("Mode", select(Some(talk.mode))),
        ("Topic", text(&talk.topic)),
        ("Minutes", number(Some(talk.minutes))),
        (
            "Words per minute",
            number(talk.words_per_minute.map(f64::from)),
        ),
        ("Answers", whole(i64::from(talk.answers))),
        ("Corrections", text(&corrections)),
        ("App", select(Some(APP_NAME))),
        ("Key", text(key)),
    ])
}

pub fn mistake_properties(mistake: &MistakeExport, key: &str, talk_page: Option<&str>) -> Value {
    object(vec![
        ("Name", title(&mistake.better)),
        ("What I said", text(&mistake.said)),
        ("Better", text(&mistake.better)),
        ("Why", text(&mistake.why)),
        ("Eva's question", text(&mistake.question)),
        ("My whole answer", text(&mistake.answer)),
        ("Rule", select(mistake.rule_title)),
        ("Category", select(Some(mistake.category.as_str()))),
        ("Status", select(Some(mistake.status.label()))),
        ("Step", whole(mistake.step)),
        ("Times seen", whole(mistake.times_seen)),
        ("Last seen", date(mistake.last_seen.as_deref())),
        ("Next review", date(mistake.next_review.as_deref())),
        ("Talk", relation(talk_page)),
        ("Key", text(key)),
    ])
}

pub fn phrase_properties(phrase: &PhraseExport, key: &str, talk_page: Option<&str>) -> Value {
    object(vec![
        ("Name", title(&phrase.phrase)),
        ("Meaning", text(&phrase.meaning)),
        ("My example", text(&phrase.example)),
        ("Status", select(Some(phrase.status.label()))),
        ("Next review", date(phrase.next_review.as_deref())),
        ("Added", date(phrase.added.as_deref())),
        ("Talk", relation(talk_page)),
        ("Key", text(key)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notion_export::test_support::a_mistake;

    #[test]
    fn keys_are_stable_and_differ_by_kind_and_computer() {
        assert_eq!(mistake_key("a"), mistake_key("a"));
        assert_eq!(mistake_key("a").len(), 64);
        assert_ne!(mistake_key("a"), phrase_key("a"));
        assert_ne!(talk_key("one", 1), talk_key("two", 1));
        assert_eq!(
            fingerprint("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn a_mistake_becomes_the_columns_of_its_table() {
        let mistake = a_mistake("he go");
        let properties = mistake_properties(&mistake, "key", Some("talk-page"));
        assert_eq!(
            properties["Better"]["rich_text"][0]["text"]["content"],
            "He goes."
        );
        assert_eq!(properties["Status"]["select"]["name"], "New");
        assert_eq!(properties["Talk"]["relation"][0]["id"], "talk-page");
        assert_eq!(properties["Rule"]["select"], Value::Null);
        assert_eq!(
            mistake_properties(&mistake, "key", None)["Talk"]["relation"],
            json!([])
        );
    }

    #[test]
    fn long_text_is_split_on_character_boundaries_within_the_notion_limit() {
        let long = "é😀".repeat(1_500);
        let parts = text_parts(&long);
        assert!(parts
            .iter()
            .all(|part| part.encode_utf16().count() <= MAX_TEXT_UNITS));
        assert_eq!(parts.concat(), long);
    }

    #[test]
    fn a_long_title_is_cut_to_one_hundred_characters() {
        let value = title(&"word ".repeat(50));
        let content = value["title"][0]["text"]["content"].as_str().unwrap();
        assert!(content.chars().count() <= MAX_TITLE_CHARS);
        assert!(content.ends_with('…'));
    }
}
