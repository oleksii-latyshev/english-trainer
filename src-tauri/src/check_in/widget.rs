use super::constructions::Construction;
use serde::Serialize;

pub const SHOWN_DUE_PHRASES: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuePhrase {
    pub phrase: String,
    pub meaning: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DueMemory {
    pub phrases: Vec<DuePhrase>,
    pub count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WidgetCardKind {
    Construction,
    Due,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WidgetCard {
    pub kind: WidgetCardKind,
    pub title: String,
    pub meaning: String,
    pub example: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WidgetSnapshot {
    pub cards: Vec<WidgetCard>,
    pub due_count: usize,
}

pub fn widget_snapshot(construction: &Construction, due: &DueMemory) -> WidgetSnapshot {
    let today = WidgetCard {
        kind: WidgetCardKind::Construction,
        title: construction.text.into(),
        meaning: construction.meaning.into(),
        example: construction.example.into(),
    };
    let due_cards = due
        .phrases
        .iter()
        .take(SHOWN_DUE_PHRASES)
        .map(|phrase| WidgetCard {
            kind: WidgetCardKind::Due,
            title: phrase.phrase.clone(),
            meaning: phrase.meaning.clone(),
            example: String::new(),
        });
    WidgetSnapshot {
        cards: std::iter::once(today).chain(due_cards).collect(),
        due_count: due.count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_in::constructions::CONSTRUCTIONS;

    fn due(count: usize) -> DueMemory {
        DueMemory {
            phrases: (0..count)
                .map(|index| DuePhrase {
                    phrase: format!("phrase {index}"),
                    meaning: format!("meaning {index}"),
                })
                .collect(),
            count,
        }
    }

    #[test]
    fn the_construction_of_the_day_comes_first_with_its_meaning_and_example() {
        let construction = &CONSTRUCTIONS[0];
        let snapshot = widget_snapshot(construction, &DueMemory::default());
        assert_eq!(
            snapshot,
            WidgetSnapshot {
                cards: vec![WidgetCard {
                    kind: WidgetCardKind::Construction,
                    title: construction.text.into(),
                    meaning: construction.meaning.into(),
                    example: construction.example.into(),
                }],
                due_count: 0,
            }
        );
    }

    #[test]
    fn only_a_few_due_phrases_follow_but_the_count_covers_them_all() {
        let snapshot = widget_snapshot(&CONSTRUCTIONS[0], &due(5));
        assert_eq!(snapshot.cards.len(), 1 + SHOWN_DUE_PHRASES);
        assert_eq!(snapshot.cards[1].kind, WidgetCardKind::Due);
        assert_eq!(snapshot.cards[1].title, "phrase 0");
        assert_eq!(snapshot.due_count, 5);
    }

    #[test]
    fn the_snapshot_file_holds_only_the_card_fields_and_the_count() {
        let json = serde_json::to_value(widget_snapshot(&CONSTRUCTIONS[0], &due(1))).unwrap();
        assert_eq!(json["cards"][1]["kind"], "due");
        let mut keys: Vec<_> = json["cards"][0]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        keys.sort();
        assert_eq!(keys, ["example", "kind", "meaning", "title"]);
    }
}
