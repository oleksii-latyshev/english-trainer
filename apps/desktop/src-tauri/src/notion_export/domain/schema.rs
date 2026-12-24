use serde_json::{json, Map, Value};

pub const PROFILE_PAGE_TITLE: &str = "My English";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Table {
    Talks,
    Mistakes,
    Phrases,
}

impl Table {
    pub const IN_SYNC_ORDER: [Self; 3] = [Self::Talks, Self::Mistakes, Self::Phrases];

    pub fn title(self) -> &'static str {
        match self {
            Self::Talks => "Talks",
            Self::Mistakes => "Mistakes",
            Self::Phrases => "Phrases",
        }
    }

    pub fn row_kind(self) -> &'static str {
        match self {
            Self::Talks => "talk",
            Self::Mistakes => "mistake",
            Self::Phrases => "phrase",
        }
    }

    pub fn properties(self, talks_source_id: Option<&str>) -> Value {
        let title = json!({"title": {}});
        let text = json!({"rich_text": {}});
        let select = json!({"select": {}});
        let number = json!({"number": {"format": "number"}});
        let date = json!({"date": {}});
        let mut columns: Vec<(&str, &Value)> = match self {
            Self::Talks => vec![
                ("Name", &title),
                ("Date", &date),
                ("Mode", &select),
                ("Topic", &text),
                ("Minutes", &number),
                ("Words per minute", &number),
                ("Answers", &number),
                ("Corrections", &text),
                ("App", &select),
            ],
            Self::Mistakes => vec![
                ("Name", &title),
                ("What I said", &text),
                ("Better", &text),
                ("Why", &text),
                ("Eva's question", &text),
                ("My whole answer", &text),
                ("Rule", &select),
                ("Category", &select),
                ("Status", &select),
                ("Step", &number),
                ("Times seen", &number),
                ("Last seen", &date),
                ("Next review", &date),
            ],
            Self::Phrases => vec![
                ("Name", &title),
                ("Meaning", &text),
                ("My example", &text),
                ("Status", &select),
                ("Next review", &date),
                ("Added", &date),
            ],
        };
        columns.push(("Key", &text));
        let mut properties: Map<String, Value> = columns
            .into_iter()
            .map(|(name, schema)| (name.to_owned(), schema.clone()))
            .collect();
        if let (Self::Mistakes | Self::Phrases, Some(talks)) = (self, talks_source_id) {
            properties.insert(
                "Talk".to_owned(),
                json!({"relation": {"data_source_id": talks, "single_property": {}}}),
            );
        }
        Value::Object(properties)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_table_has_a_title_and_a_key_and_only_learning_tables_link_to_talks() {
        for table in Table::IN_SYNC_ORDER {
            let properties = table.properties(Some("talks"));
            assert!(properties["Name"]["title"].is_object());
            assert!(properties["Key"]["rich_text"].is_object());
            assert_eq!(
                properties.get("Talk").is_some(),
                table != Table::Talks,
                "{table:?}"
            );
        }
    }
}
