use super::{weekly::Week, ProgressSession, TimedAnswer};
use serde::Serialize;
use std::ops::RangeInclusive;
use ts_rs::TS;

pub const DEFAULT_PACE_TARGET: u32 = 120;
pub const PACE_TARGET_RANGE: RangeInclusive<u32> = 60..=200;
pub const MIN_TIMED_ANSWER_MS: u64 = 5_000;
pub const RECENT_CONVERSATIONS: usize = 5;
pub const LISTED_CONVERSATIONS: usize = 10;

const MS_PER_MINUTE: f64 = 60_000.0;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ConversationPace {
    pub session_id: u64,
    pub date: String,
    pub words_per_minute: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PaceTrend {
    pub per_week: Vec<Option<u32>>,
    pub conversations: Vec<ConversationPace>,
    pub recent: Option<u32>,
    pub target: u32,
    pub is_below_target: bool,
}

pub fn is_valid_target(words_per_minute: u32) -> bool {
    PACE_TARGET_RANGE.contains(&words_per_minute)
}

pub fn words_per_minute<'a>(answers: impl IntoIterator<Item = &'a TimedAnswer>) -> Option<u32> {
    let (words, ms) = answers
        .into_iter()
        .filter(|answer| answer.duration_ms >= MIN_TIMED_ANSWER_MS)
        .fold((0u64, 0u64), |(words, ms), answer| {
            (words + answer.words, ms + answer.duration_ms)
        });
    (ms > 0).then(|| (words as f64 / (ms as f64 / MS_PER_MINUTE)).round() as u32)
}

fn median(values: &mut [u32]) -> Option<u32> {
    values.sort_unstable();
    let middle = values.len() / 2;
    match values.len() {
        0 => None,
        length if length % 2 == 1 => Some(values[middle]),
        _ => Some((values[middle - 1] + values[middle]).div_ceil(2)),
    }
}

pub(super) fn week_pace(week: &Week) -> Option<u32> {
    words_per_minute(
        week.sessions
            .iter()
            .flat_map(|session| &session.timed_answers),
    )
}

pub(super) fn pace_trend(
    sessions: &[ProgressSession],
    per_week: Vec<Option<u32>>,
    target: u32,
) -> PaceTrend {
    let mut ordered: Vec<&ProgressSession> = sessions.iter().collect();
    ordered.sort_by_key(|session| session.id);
    let paced: Vec<ConversationPace> = ordered
        .into_iter()
        .filter_map(|session| {
            words_per_minute(&session.timed_answers).map(|words_per_minute| ConversationPace {
                session_id: session.id,
                date: session.started_on.clone(),
                words_per_minute,
            })
        })
        .collect();
    let mut recent: Vec<u32> = paced
        .iter()
        .rev()
        .take(RECENT_CONVERSATIONS)
        .map(|pace| pace.words_per_minute)
        .collect();
    let recent = median(&mut recent);
    let listed_from = paced.len().saturating_sub(LISTED_CONVERSATIONS);
    PaceTrend {
        per_week,
        conversations: paced[listed_from..].to_vec(),
        recent,
        target,
        is_below_target: recent.is_some_and(|pace| pace < target),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timed(words: u64, seconds: u64) -> TimedAnswer {
        TimedAnswer {
            words,
            duration_ms: seconds * 1_000,
        }
    }

    fn session(id: u64, answers: Vec<TimedAnswer>) -> ProgressSession {
        ProgressSession {
            id,
            weeks_ago: 0,
            started_on: format!("2026-12-{id:02}"),
            active_ms: 0,
            is_text_chat: false,
            answers: Vec::new(),
            timed_answers: answers,
        }
    }

    #[test]
    fn pace_is_total_words_over_total_speaking_time() {
        assert_eq!(words_per_minute(&[timed(30, 20), timed(60, 40)]), Some(90));
    }

    #[test]
    fn answers_under_five_seconds_are_left_out() {
        assert_eq!(words_per_minute(&[timed(30, 20), timed(20, 4)]), Some(90));
        assert_eq!(words_per_minute(&[timed(20, 4)]), None);
        assert_eq!(words_per_minute(&[]), None);
    }

    #[test]
    fn recent_pace_is_the_median_of_the_last_five_conversations() {
        let paces = [200, 60, 80, 100, 90, 70];
        let sessions: Vec<ProgressSession> = paces
            .iter()
            .enumerate()
            .map(|(index, &pace)| session(index as u64 + 1, vec![timed(pace, 60)]))
            .collect();

        let trend = pace_trend(&sessions, Vec::new(), DEFAULT_PACE_TARGET);

        assert_eq!(trend.recent, Some(80));
        assert!(trend.is_below_target);
        assert_eq!(trend.conversations.len(), 6);
        assert_eq!(trend.conversations[0].words_per_minute, 200);
        assert_eq!(trend.conversations[5].date, "2026-12-06");
    }

    #[test]
    fn an_even_count_takes_the_middle_two_and_rounds_up() {
        let sessions = vec![
            session(1, vec![timed(87, 60)]),
            session(2, vec![timed(120, 60)]),
        ];

        let trend = pace_trend(&sessions, Vec::new(), 104);

        assert_eq!(trend.recent, Some(104));
        assert!(!trend.is_below_target);
    }

    #[test]
    fn conversations_without_timed_answers_are_skipped_and_only_the_last_ten_are_listed() {
        let mut sessions: Vec<ProgressSession> = (1..=12)
            .map(|id| session(id, vec![timed(100, 60)]))
            .collect();
        sessions.push(session(13, vec![timed(10, 3)]));

        let trend = pace_trend(&sessions, Vec::new(), DEFAULT_PACE_TARGET);

        assert_eq!(trend.conversations.len(), LISTED_CONVERSATIONS);
        assert_eq!(trend.conversations[0].session_id, 3);
        assert_eq!(trend.conversations[9].session_id, 12);
    }

    #[test]
    fn no_timed_answers_means_no_recent_pace_and_no_offer() {
        let trend = pace_trend(&[session(1, Vec::new())], Vec::new(), DEFAULT_PACE_TARGET);

        assert_eq!(trend.recent, None);
        assert!(!trend.is_below_target);
        assert!(trend.conversations.is_empty());
    }

    #[test]
    fn targets_outside_sixty_to_two_hundred_are_refused() {
        assert!(is_valid_target(60));
        assert!(is_valid_target(200));
        assert!(!is_valid_target(59));
        assert!(!is_valid_target(201));
    }
}
