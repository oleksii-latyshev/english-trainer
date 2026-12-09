use crate::learning::habits::{content_words, filler_rate, one_decimal};
use serde::{Deserialize, Serialize};

pub const FULL_ROUND_COUNT: usize = 3;
pub const SHORT_ROUND_COUNT: usize = 1;

pub fn is_valid_round_count(count: usize) -> bool {
    count == FULL_ROUND_COUNT || count == SHORT_ROUND_COUNT
}
const MS_PER_MINUTE: f64 = 60_000.0;
const MOSTLY_CARRIED_PERCENT: u32 = 70;
const HALF_CARRIED_PERCENT: u32 = 40;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct RetellRoundInput {
    pub transcript: String,
    pub duration_ms: u64,
    pub long_pauses: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum RetellMetricKind {
    Pace,
    Pauses,
    Fillers,
    Content,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct RetellMetric {
    pub kind: RetellMetricKind,
    pub label: String,
    pub unit: String,
    pub values: Vec<f64>,
    pub reading: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct RetellResult {
    pub metrics: Vec<RetellMetric>,
}

fn words_in(text: &str) -> usize {
    text.split_whitespace().count()
}

pub fn words_per_minute(round: &RetellRoundInput) -> f64 {
    if round.duration_ms == 0 {
        return 0.0;
    }
    (words_in(&round.transcript) as f64 * MS_PER_MINUTE / round.duration_ms as f64).round()
}

pub fn pauses_per_minute(round: &RetellRoundInput) -> f64 {
    if round.duration_ms == 0 {
        return 0.0;
    }
    one_decimal(f64::from(round.long_pauses) * MS_PER_MINUTE / round.duration_ms as f64)
}

pub fn fillers_per_100_words(round: &RetellRoundInput) -> f64 {
    filler_rate(&round.transcript).unwrap_or(0.0)
}

pub fn content_carried_percent(first: &str, last: &str) -> u32 {
    let first_words = content_words(first);
    if first_words.is_empty() {
        return 0;
    }
    let last_words = content_words(last);
    let carried = first_words.intersection(&last_words).count();
    u32::try_from((carried * 100 + first_words.len() / 2) / first_words.len()).unwrap_or(100)
}

fn trimmed(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    }
}

fn points(values: &[f64]) -> String {
    values
        .iter()
        .map(|value| trimmed(*value))
        .collect::<Vec<_>>()
        .join(" → ")
}

fn is_rising(values: &[f64]) -> bool {
    values.windows(2).all(|pair| pair[1] > pair[0])
}

fn is_falling(values: &[f64]) -> bool {
    values.windows(2).all(|pair| pair[1] < pair[0])
}

fn first_and_last(values: &[f64]) -> (f64, f64) {
    (
        values.first().copied().unwrap_or(0.0),
        values.last().copied().unwrap_or(0.0),
    )
}

fn pace_reading(values: &[f64]) -> String {
    let (first, last) = first_and_last(values);
    let shown = points(values);
    if values.len() == 1 {
        format!("{shown} words a minute")
    } else if is_rising(values) {
        format!("Faster each time: {shown} wpm")
    } else if last > first {
        format!("Faster by the last round: {shown} wpm")
    } else if last == first {
        format!("A steady pace: {shown} wpm")
    } else {
        format!("A little slower this time: {shown} wpm")
    }
}

fn falling_reading(values: &[f64], each_time: &str, last_round: &str, unit: &str) -> String {
    let (first, last) = first_and_last(values);
    let shown = points(values);
    if values.len() == 1 {
        return if last == 0.0 {
            format!("None: {shown} {unit}")
        } else {
            format!("{shown} {unit}")
        };
    }
    if values.iter().all(|value| *value == 0.0) {
        return format!("None in any round: {shown} {unit}");
    }
    if is_falling(values) {
        format!("{each_time}: {shown} {unit}")
    } else if last < first {
        format!("{last_round}: {shown} {unit}")
    } else {
        format!("About the same each time: {shown} {unit}")
    }
}

fn content_reading(percent: u32) -> String {
    if percent >= MOSTLY_CARRIED_PERCENT {
        format!("Most of your first telling came with you: {percent}% of its words")
    } else if percent >= HALF_CARRIED_PERCENT {
        format!("About half of your first telling came with you: {percent}% of its words")
    } else {
        format!("You told it a new way: {percent}% of the first words came back")
    }
}

pub fn summarise(rounds: &[RetellRoundInput]) -> RetellResult {
    let pace: Vec<f64> = rounds.iter().map(words_per_minute).collect();
    let pauses: Vec<f64> = rounds.iter().map(pauses_per_minute).collect();
    let fillers: Vec<f64> = rounds.iter().map(fillers_per_100_words).collect();
    let carried = match (rounds.first(), rounds.last()) {
        (Some(first), Some(last)) => content_carried_percent(&first.transcript, &last.transcript),
        _ => 0,
    };
    let mut metrics = vec![
        RetellMetric {
            kind: RetellMetricKind::Pace,
            label: "Pace".into(),
            unit: "words a minute".into(),
            reading: pace_reading(&pace),
            values: pace,
        },
        RetellMetric {
            kind: RetellMetricKind::Pauses,
            label: "Long pauses".into(),
            unit: "a minute".into(),
            reading: falling_reading(
                &pauses,
                "Smoother each time",
                "Smoother by the last round",
                "pauses a minute",
            ),
            values: pauses,
        },
        RetellMetric {
            kind: RetellMetricKind::Fillers,
            label: "Fillers".into(),
            unit: "per 100 words".into(),
            reading: falling_reading(
                &fillers,
                "Cleaner each time",
                "Cleaner by the last round",
                "per 100 words",
            ),
            values: fillers,
        },
    ];
    if rounds.len() > SHORT_ROUND_COUNT {
        metrics.push(RetellMetric {
            kind: RetellMetricKind::Content,
            label: "Same story".into(),
            unit: "% of round 1 words in round 3".into(),
            reading: content_reading(carried),
            values: vec![f64::from(carried)],
        });
    }
    RetellResult { metrics }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round(transcript: &str, duration_ms: u64, long_pauses: u32) -> RetellRoundInput {
        RetellRoundInput {
            transcript: transcript.into(),
            duration_ms,
            long_pauses,
        }
    }

    fn words(count: usize) -> String {
        vec!["word"; count].join(" ")
    }

    #[test]
    fn pace_is_words_per_minute_of_the_round() {
        assert_eq!(words_per_minute(&round(&words(360), 240_000, 0)), 90.0);
        assert_eq!(words_per_minute(&round(&words(100), 0, 0)), 0.0);
    }

    #[test]
    fn pauses_are_counted_per_minute_to_one_decimal() {
        assert_eq!(pauses_per_minute(&round("a", 180_000, 8)), 2.7);
        assert_eq!(pauses_per_minute(&round("a", 0, 8)), 0.0);
    }

    #[test]
    fn fillers_use_the_habit_words_per_100() {
        let text = "really really I mean it was just a bug and the fix was good";
        assert_eq!(fillers_per_100_words(&round(text, 1_000, 0)), 21.4);
        assert_eq!(fillers_per_100_words(&round("", 1_000, 0)), 0.0);
    }

    #[test]
    fn content_carried_is_the_share_of_the_first_words_said_again() {
        let first = "I chased a memory leak in the parser last week";
        let last = "Last week I chased a memory leak in the parser for days";
        assert_eq!(content_carried_percent(first, last), 100);
        assert_eq!(
            content_carried_percent(first, "We went to the sea yesterday"),
            0
        );
    }

    #[test]
    fn plural_and_singular_count_as_the_same_content_word() {
        assert_eq!(
            content_carried_percent("parsers crashed", "the parser crashed"),
            100
        );
    }

    #[test]
    fn a_first_round_without_content_carries_nothing() {
        assert_eq!(content_carried_percent("", "a memory leak"), 0);
    }

    #[test]
    fn a_faster_run_is_read_as_faster_each_time() {
        let rounds = [
            round(&words(368), 240_000, 8),
            round(&words(324), 180_000, 6),
            round(&words(242), 120_000, 2),
        ];
        let result = summarise(&rounds);
        assert_eq!(result.metrics[0].values, [92.0, 108.0, 121.0]);
        assert_eq!(
            result.metrics[0].reading,
            "Faster each time: 92 → 108 → 121 wpm"
        );
        assert_eq!(
            result.metrics[1].reading,
            "Smoother by the last round: 2 → 2 → 1 pauses a minute"
        );
    }

    #[test]
    fn a_single_round_reads_as_plain_values_without_a_content_metric() {
        let result = summarise(&[round(&words(112), 60_000, 2)]);
        let kinds: Vec<_> = result.metrics.iter().map(|metric| metric.kind).collect();
        assert_eq!(
            kinds,
            [
                RetellMetricKind::Pace,
                RetellMetricKind::Pauses,
                RetellMetricKind::Fillers
            ]
        );
        assert_eq!(result.metrics[0].values, [112.0]);
        assert_eq!(result.metrics[0].reading, "112 words a minute");
        assert_eq!(result.metrics[1].reading, "2 pauses a minute");
        assert_eq!(result.metrics[2].reading, "None: 0 per 100 words");
    }

    #[test]
    fn only_one_or_three_rounds_are_valid() {
        assert!(is_valid_round_count(1));
        assert!(is_valid_round_count(3));
        assert!(!is_valid_round_count(2));
        assert!(!is_valid_round_count(0));
    }

    #[test]
    fn the_four_metrics_come_in_a_fixed_order() {
        let rounds = [round("a", 1, 0), round("a", 1, 0), round("a", 1, 0)];
        let kinds: Vec<_> = summarise(&rounds)
            .metrics
            .iter()
            .map(|metric| metric.kind)
            .collect();
        assert_eq!(
            kinds,
            [
                RetellMetricKind::Pace,
                RetellMetricKind::Pauses,
                RetellMetricKind::Fillers,
                RetellMetricKind::Content
            ]
        );
    }

    #[test]
    fn readings_stay_calm_when_the_last_round_is_slower() {
        assert_eq!(
            pace_reading(&[120.0, 110.0, 100.0]),
            "A little slower this time: 120 → 110 → 100 wpm"
        );
        assert_eq!(
            pace_reading(&[100.0, 90.0, 110.0]),
            "Faster by the last round: 100 → 90 → 110 wpm"
        );
    }

    #[test]
    fn pauses_and_fillers_read_as_none_when_all_zero() {
        assert_eq!(
            falling_reading(&[0.0, 0.0, 0.0], "a", "b", "per 100 words"),
            "None in any round: 0 → 0 → 0 per 100 words"
        );
    }

    #[test]
    fn content_readings_follow_the_share_carried() {
        assert!(content_reading(80).starts_with("Most of"));
        assert!(content_reading(50).starts_with("About half"));
        assert!(content_reading(10).starts_with("You told it a new way"));
    }
}
