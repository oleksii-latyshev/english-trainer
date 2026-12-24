use crate::learning::calque::{calque_source, CalqueSource};
use crate::learning::normalization::normalize_phrase;
use serde_json::Value;
use std::collections::HashSet;

const MIN_REPLACEMENTS: usize = 2;
const MAX_REPLACEMENTS: usize = 3;
const MAX_REPLACEMENT_WORDS: usize = 6;
const MAX_REPLACEMENT_CHARS: usize = 40;
const MAX_WHY_CHARS: usize = 240;
const MAX_SITUATION_CHARS: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub phrase: String,
    pub is_crutch: bool,
    pub why: String,
    pub situation: String,
    pub replacements: Vec<String>,
    pub calque: Option<CalqueSource>,
}

fn text_within(value: &Value, max_chars: usize) -> Option<String> {
    let text = value
        .as_str()?
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    (!text.is_empty() && text.chars().count() <= max_chars).then_some(text)
}

fn replacements_of(value: &Value, phrase: &str) -> Option<Vec<String>> {
    let replacements: Vec<String> = value
        .as_array()?
        .iter()
        .map(|item| text_within(item, MAX_REPLACEMENT_CHARS))
        .collect::<Option<_>>()?;
    let own = normalize_phrase(phrase);
    let mut seen = HashSet::new();
    let is_valid = (MIN_REPLACEMENTS..=MAX_REPLACEMENTS).contains(&replacements.len())
        && replacements.iter().all(|replacement| {
            let normalized = normalize_phrase(replacement);
            let words = normalized
                .split(' ')
                .filter(|word| !word.is_empty())
                .count();
            (1..=MAX_REPLACEMENT_WORDS).contains(&words)
                && normalized != own
                && seen.insert(normalized)
        });
    is_valid.then_some(replacements)
}

fn verdict_of(asked: &[String], item: &Value, native_language: &str) -> Option<Verdict> {
    let named = normalize_phrase(item.get("phrase")?.as_str()?);
    let phrase = asked
        .iter()
        .find(|phrase| normalize_phrase(phrase) == named)?
        .clone();
    match item.get("kind")?.as_str()?.trim().to_lowercase().as_str() {
        "natural" => Some(Verdict {
            phrase,
            is_crutch: false,
            why: item
                .get("why")
                .and_then(|why| text_within(why, MAX_WHY_CHARS))
                .unwrap_or_default(),
            situation: item
                .get("situation")
                .and_then(|situation| text_within(situation, MAX_SITUATION_CHARS))
                .unwrap_or_default(),
            replacements: Vec::new(),
            calque: None,
        }),
        kind @ ("crutch" | "calque") => Some(Verdict {
            is_crutch: true,
            calque: (kind == "calque")
                .then(|| {
                    calque_source(
                        item.get("calque_source").and_then(Value::as_str),
                        native_language,
                    )
                })
                .flatten(),
            why: text_within(item.get("why")?, MAX_WHY_CHARS)?,
            situation: text_within(item.get("situation")?, MAX_SITUATION_CHARS)?,
            replacements: replacements_of(item.get("replacements")?, &phrase)?,
            phrase,
        }),
        _ => None,
    }
}

pub fn validate(asked: &[String], raw: Value, native_language: &str) -> Vec<Verdict> {
    let Some(items) = raw.get("verdicts").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut verdicts: Vec<Verdict> = Vec::new();
    for verdict in items
        .iter()
        .filter_map(|item| verdict_of(asked, item, native_language))
    {
        if verdicts.iter().all(|kept| kept.phrase != verdict.phrase) {
            verdicts.push(verdict);
        }
    }
    verdicts
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn asked() -> Vec<String> {
        vec!["a little bit".to_string(), "i want to".to_string()]
    }

    fn crutch() -> Value {
        json!({
            "phrase": "a little bit",
            "kind": "crutch",
            "why": "It softens everything and sounds unsure.",
            "situation": "when you describe how you feel",
            "replacements": ["slightly", "somewhat"]
        })
    }

    fn validated(item: Value) -> Vec<Verdict> {
        validate(&asked(), json!({ "verdicts": [item] }), "ru")
    }

    fn with(field: &str, value: Value) -> Value {
        let mut item = crutch();
        item[field] = value;
        item
    }

    #[test]
    fn a_crutch_with_replacements_why_and_situation_is_accepted() {
        let verdicts = validated(crutch());
        assert_eq!(
            verdicts,
            [Verdict {
                phrase: "a little bit".into(),
                is_crutch: true,
                why: "It softens everything and sounds unsure.".into(),
                situation: "when you describe how you feel".into(),
                replacements: vec!["slightly".into(), "somewhat".into()],
                calque: None,
            }]
        );
    }

    #[test]
    fn a_calque_counts_as_a_crutch_and_the_kind_ignores_case() {
        let verdicts = validated(with("kind", json!(" Calque ")));
        assert!(verdicts[0].is_crutch);
    }

    #[test]
    fn a_calque_keeps_its_native_source_and_a_crutch_never_has_one() {
        let mut calque = with("kind", json!("calque"));
        calque["calque_source"] = json!("немного");
        assert_eq!(
            validated(calque)[0].calque,
            Some(CalqueSource {
                phrase: "немного".into(),
                language: "ru".into(),
            })
        );
        let mut crutch = crutch();
        crutch["calque_source"] = json!("немного");
        assert_eq!(validated(crutch)[0].calque, None);
    }

    #[test]
    fn a_calque_with_an_invalid_source_is_kept_without_the_source() {
        let mut calque = with("kind", json!("calque"));
        calque["calque_source"] = json!("a little bit");
        let verdicts = validated(calque);
        assert_eq!(verdicts.len(), 1);
        assert_eq!(verdicts[0].calque, None);
    }

    #[test]
    fn a_natural_chunk_needs_no_replacements_or_text() {
        let verdicts = validated(json!({
            "phrase": "I want to",
            "kind": "natural",
            "why": "",
            "situation": "",
            "replacements": []
        }));
        assert_eq!(verdicts.len(), 1);
        assert_eq!(verdicts[0].phrase, "i want to");
        assert!(!verdicts[0].is_crutch);
        assert!(verdicts[0].replacements.is_empty());
    }

    #[test]
    fn unknown_phrases_and_kinds_are_ignored() {
        assert!(validated(with("phrase", json!("something else"))).is_empty());
        assert!(validated(with("kind", json!("rude"))).is_empty());
        assert!(validate(&asked(), json!({"other": 1}), "ru").is_empty());
        assert!(validate(&asked(), json!("text"), "ru").is_empty());
    }

    #[test]
    fn a_crutch_needs_two_or_three_replacements() {
        assert!(validated(with("replacements", json!(["slightly"]))).is_empty());
        assert!(validated(with("replacements", json!(["a", "b", "c", "d"]))).is_empty());
        assert_eq!(
            validated(with(
                "replacements",
                json!(["slightly", "somewhat", "kind of"])
            ))
            .len(),
            1
        );
    }

    #[test]
    fn replacements_must_be_distinct_short_and_different_from_the_phrase() {
        assert!(validated(with("replacements", json!(["slightly", "Slightly."]))).is_empty());
        assert!(validated(with("replacements", json!(["slightly", "A little bit"]))).is_empty());
        assert!(validated(with(
            "replacements",
            json!(["slightly", "one two three four five six seven"])
        ))
        .is_empty());
        assert!(validated(with(
            "replacements",
            json!([
                "slightly",
                "a very very long replacement that is over forty"
            ])
        ))
        .is_empty());
        assert!(validated(with("replacements", json!(["slightly", ""]))).is_empty());
        assert!(validated(with("replacements", json!(["slightly", 3]))).is_empty());
    }

    #[test]
    fn why_and_situation_are_required_and_bounded_for_a_crutch() {
        assert!(validated(with("why", json!(""))).is_empty());
        assert!(validated(with("why", json!("x".repeat(241)))).is_empty());
        assert_eq!(validated(with("why", json!("x".repeat(240)))).len(), 1);
        assert!(validated(with("situation", json!(" "))).is_empty());
        assert!(validated(with("situation", json!("x".repeat(121)))).is_empty());
        assert!(validated(crutch().as_object().map_or(Value::Null, |item| {
            let mut item = item.clone();
            item.remove("situation");
            Value::Object(item)
        }))
        .is_empty());
    }

    #[test]
    fn one_bad_verdict_does_not_drop_the_others_and_repeats_are_ignored() {
        let verdicts = validate(
            &asked(),
            json!({ "verdicts": [
                with("replacements", json!([])),
                json!({"phrase": "i want to", "kind": "natural", "why": "", "situation": "", "replacements": []}),
                json!({"phrase": "i want to", "kind": "crutch", "why": "w", "situation": "s", "replacements": ["I'd like to", "I plan to"]}),
            ]}),
            "ru",
        );
        assert_eq!(verdicts.len(), 1);
        assert!(!verdicts[0].is_crutch);
    }
}
