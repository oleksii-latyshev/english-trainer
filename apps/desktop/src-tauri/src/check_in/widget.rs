use super::{
    domain::Moment,
    phrase_of_hour::{day_timeline, HourEntry, HourPools},
};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuePhrase {
    pub phrase: String,
    pub meaning: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DueMemory {
    pub phrases: Vec<DuePhrase>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WidgetSnapshot {
    pub entries: Vec<HourEntry>,
}

pub fn widget_snapshot(pools: &HourPools, moment: &Moment) -> WidgetSnapshot {
    WidgetSnapshot {
        entries: day_timeline(pools, moment),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_in::phrase_of_hour::PoolPhrase;

    #[test]
    fn the_snapshot_holds_phrase_level_hours_and_nothing_the_learner_said() {
        let pools = HourPools {
            today: vec![PoolPhrase {
                text: "on the fence".into(),
                needles: vec!["on the fence".into()],
                meaning: "undecided".into(),
                when: Some("You cannot choose yet.".into()),
                example: Some("I'm on the fence about it.".into()),
            }],
            due: vec![],
        };
        let moment = Moment {
            epoch_ms: 3_600_000,
            local_day: 0,
            minute_of_day: 22 * 60,
            is_weekend: false,
        };
        let json = serde_json::to_value(widget_snapshot(&pools, &moment)).unwrap();
        let first = json["entries"][0].as_object().unwrap();
        let mut keys: Vec<_> = first.keys().cloned().collect();
        keys.sort();
        assert_eq!(
            keys,
            ["at_ms", "example", "hour", "meaning", "of", "phrase", "position", "source", "when"]
        );
        assert_eq!(json["entries"].as_array().unwrap().len(), 2);
        assert_eq!(json["entries"][0]["source"], "today");
    }
}
