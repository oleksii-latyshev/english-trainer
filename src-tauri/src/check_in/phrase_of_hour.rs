use super::{
    constructions::{Construction, CONSTRUCTIONS},
    domain::Moment,
};
use serde::Serialize;
use ts_rs::TS;

pub const PIPS: usize = 4;
const HOURS_PER_DAY: i64 = 24;
const HOUR_MS: i64 = 60 * 60 * 1000;
const MINUTE_MS: i64 = 60 * 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolPhrase {
    pub text: String,
    pub needles: Vec<String>,
    pub meaning: String,
    pub when: Option<String>,
    pub example: Option<String>,
}

impl From<&Construction> for PoolPhrase {
    fn from(construction: &Construction) -> Self {
        Self {
            text: construction.text.into(),
            needles: std::iter::once(construction.phrase)
                .chain(construction.forms.iter().copied())
                .map(String::from)
                .collect(),
            meaning: construction.meaning.into(),
            when: Some(construction.when.into()),
            example: Some(construction.example.into()),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HourPools {
    pub today: Vec<PoolPhrase>,
    pub due: Vec<PoolPhrase>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum HourSource {
    Today,
    Due,
    Construction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct MarkedExample {
    pub before: String,
    pub mark: String,
    pub after: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct HourPhrase {
    pub hour: u8,
    pub phrase: String,
    pub meaning: String,
    pub when: Option<String>,
    pub example: Option<MarkedExample>,
    pub source: HourSource,
    pub position: u8,
    pub of: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HourEntry {
    pub at_ms: i64,
    #[serde(flatten)]
    pub phrase: HourPhrase,
}

fn normal(character: char) -> char {
    match character {
        '\u{2019}' | '\u{2018}' | '`' => '\'',
        other => other.to_lowercase().next().unwrap_or(other),
    }
}

pub fn mark_example(example: &str, needles: &[String]) -> MarkedExample {
    let characters: Vec<(usize, char)> = example.char_indices().collect();
    let folded: Vec<char> = characters
        .iter()
        .map(|(_, character)| normal(*character))
        .collect();
    for needle in needles {
        let wanted: Vec<char> = needle.trim().chars().map(normal).collect();
        if wanted.is_empty() || wanted.len() > folded.len() {
            continue;
        }
        let Some(start) = folded
            .windows(wanted.len())
            .position(|window| window == wanted.as_slice())
        else {
            continue;
        };
        let from = characters[start].0;
        let to = characters
            .get(start + wanted.len())
            .map_or(example.len(), |(offset, _)| *offset);
        return MarkedExample {
            before: example[..from].into(),
            mark: example[from..to].into(),
            after: example[to..].into(),
        };
    }
    MarkedExample {
        before: example.into(),
        mark: String::new(),
        after: String::new(),
    }
}

fn pick(pool: &[PoolPhrase], source: HourSource, local_day: i64, hour: u8) -> HourPhrase {
    let slot = local_day * HOURS_PER_DAY + i64::from(hour);
    let index = usize::try_from(slot.rem_euclid(pool.len() as i64)).unwrap_or(0);
    let phrase = &pool[index];
    let pips = if source == HourSource::Today {
        pool.len().min(PIPS)
    } else {
        0
    };
    HourPhrase {
        hour,
        phrase: phrase.text.clone(),
        meaning: phrase.meaning.clone(),
        when: phrase.when.clone(),
        example: phrase
            .example
            .as_deref()
            .map(|example| mark_example(example, &phrase.needles)),
        source,
        position: u8::try_from(index % pips.max(1)).unwrap_or(0),
        of: u8::try_from(pips).unwrap_or(0),
    }
}

pub fn phrase_for_hour(pools: &HourPools, local_day: i64, hour: u8) -> HourPhrase {
    if !pools.today.is_empty() {
        return pick(&pools.today, HourSource::Today, local_day, hour);
    }
    if !pools.due.is_empty() {
        return pick(&pools.due, HourSource::Due, local_day, hour);
    }
    let constructions: Vec<PoolPhrase> = CONSTRUCTIONS.iter().map(PoolPhrase::from).collect();
    pick(&constructions, HourSource::Construction, local_day, hour)
}

pub fn hour_of(moment: &Moment) -> u8 {
    u8::try_from(moment.minute_of_day / 60).unwrap_or(0)
}

pub fn day_timeline(pools: &HourPools, moment: &Moment) -> Vec<HourEntry> {
    let hour = hour_of(moment);
    let minutes_into_hour = i64::from(moment.minute_of_day % 60);
    let hour_start =
        moment.epoch_ms - moment.epoch_ms.rem_euclid(MINUTE_MS) - minutes_into_hour * MINUTE_MS;
    (hour..HOURS_PER_DAY as u8)
        .map(|at_hour| HourEntry {
            at_ms: hour_start + i64::from(at_hour - hour) * HOUR_MS,
            phrase: phrase_for_hour(pools, moment.local_day, at_hour),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pool_phrase(text: &str, example: Option<&str>) -> PoolPhrase {
        PoolPhrase {
            text: text.into(),
            needles: vec![text.into()],
            meaning: format!("meaning of {text}"),
            when: None,
            example: example.map(String::from),
        }
    }

    fn pools(today: &[&str], due: &[&str]) -> HourPools {
        HourPools {
            today: today.iter().map(|text| pool_phrase(text, None)).collect(),
            due: due.iter().map(|text| pool_phrase(text, None)).collect(),
        }
    }

    fn moment(minute_of_day: u16) -> Moment {
        Moment {
            epoch_ms: 1_000 * HOUR_MS + i64::from(minute_of_day % 60) * MINUTE_MS + 17_000,
            local_day: 41,
            minute_of_day,
            is_weekend: false,
        }
    }

    #[test]
    fn todays_phrases_come_before_due_ones_and_constructions() {
        let picked = phrase_for_hour(&pools(&["on the fence"], &["by the way"]), 41, 14);
        assert_eq!(picked.source, HourSource::Today);
        assert_eq!(picked.phrase, "on the fence");
    }

    #[test]
    fn due_phrases_come_before_constructions() {
        let picked = phrase_for_hour(&pools(&[], &["by the way"]), 41, 14);
        assert_eq!(picked.source, HourSource::Due);
        assert_eq!((picked.position, picked.of), (0, 0));
    }

    #[test]
    fn with_nothing_else_a_construction_is_shown() {
        let picked = phrase_for_hour(&pools(&[], &[]), 41, 14);
        assert_eq!(picked.source, HourSource::Construction);
        assert!(picked.when.is_some());
        assert!(picked.example.is_some());
        assert_eq!(picked.of, 0);
    }

    #[test]
    fn the_phrase_changes_every_hour_and_repeats_for_the_same_hour() {
        let pool = pools(&["a", "b", "c"], &[]);
        let hours: Vec<String> = (9..12)
            .map(|hour| phrase_for_hour(&pool, 41, hour).phrase)
            .collect();
        assert_eq!(
            hours.iter().collect::<std::collections::HashSet<_>>().len(),
            3
        );
        assert_eq!(
            phrase_for_hour(&pool, 41, 10),
            phrase_for_hour(&pool, 41, 10)
        );
    }

    #[test]
    fn the_pips_follow_today_up_to_four() {
        let two = phrase_for_hour(&pools(&["a", "b"], &[]), 41, 10);
        assert_eq!(two.of, 2);
        assert!(two.position < 2);
        let six = phrase_for_hour(&pools(&["a", "b", "c", "d", "e", "f"], &[]), 41, 10);
        assert_eq!(six.of, 4);
        assert!(six.position < 4);
    }

    #[test]
    fn the_phrase_is_marked_in_its_example_ignoring_case_and_quotes() {
        let marked = mark_example(
            "Honestly, It\u{2019}s Worth It for us.",
            &["it's worth it".into()],
        );
        assert_eq!(marked.before, "Honestly, ");
        assert_eq!(marked.mark, "It\u{2019}s Worth It");
        assert_eq!(marked.after, " for us.");
    }

    #[test]
    fn a_form_marks_the_example_when_the_phrase_itself_is_absent() {
        let marked = mark_example(
            "We kept it short.",
            &["keep it short".into(), "kept it short".into()],
        );
        assert_eq!(marked.mark, "kept it short");
        assert_eq!(marked.after, ".");
    }

    #[test]
    fn an_example_without_the_phrase_is_kept_whole() {
        let marked = mark_example("Nothing matches here.", &["no wonder".into()]);
        assert_eq!(marked.before, "Nothing matches here.");
        assert!(marked.mark.is_empty() && marked.after.is_empty());
    }

    #[test]
    fn every_construction_marks_its_own_example() {
        for construction in CONSTRUCTIONS {
            let card = PoolPhrase::from(construction);
            let marked = mark_example(construction.example, &card.needles);
            assert!(!marked.mark.is_empty(), "{}", construction.id);
        }
    }

    #[test]
    fn the_timeline_runs_from_this_hour_to_23_with_hour_starts() {
        let now = moment(14 * 60 + 25);
        let timeline = day_timeline(&pools(&["a", "b"], &[]), &now);
        assert_eq!(timeline.len(), 10);
        assert_eq!(timeline[0].phrase.hour, 14);
        assert_eq!(timeline[9].phrase.hour, 23);
        assert_eq!(timeline[0].at_ms, 1_000 * HOUR_MS);
        assert_eq!(timeline[1].at_ms, 1_001 * HOUR_MS);
        assert_eq!(
            timeline[0].phrase,
            phrase_for_hour(&pools(&["a", "b"], &[]), 41, 14)
        );
    }
}
