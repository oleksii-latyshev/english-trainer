use super::{
    pace::{pace_trend, week_pace},
    rules::rule_changes,
    CrutchTargetRow, CrutchTrend, HabitTrend, MistakeTrend, OwnSpeechExample, OwnSpeechTrend,
    Progress, ProgressData, ProgressSession, SpeakingTrend, LATEST_OWN_USES, MAX_CRUTCHES, WEEKS,
};
use crate::crutches::{
    calm_streak, uses_in_answers, words_in_answers, CALM_NEEDED, MIN_WORDS as MIN_WEEK_WORDS,
};
use crate::learning::habits::{one_decimal, rate, top_habits};
use crate::learning::session_stats::{count_words, AnswerSample, SessionStats};
use crate::speaking_activity::rounded_minutes;
use std::collections::{BTreeSet, HashMap};

pub(super) struct Week<'a> {
    pub sessions: Vec<&'a ProgressSession>,
}

impl Week<'_> {
    fn is_empty(&self) -> bool {
        self.sessions.is_empty()
    }

    pub fn words(&self) -> usize {
        self.answers()
            .map(|answer| count_words(answer) as usize)
            .sum()
    }

    fn answers(&self) -> impl Iterator<Item = &String> {
        self.sessions.iter().flat_map(|session| &session.answers)
    }

    fn text(&self) -> String {
        self.answers().cloned().collect::<Vec<_>>().join(" ")
    }

    fn spoken_ms(&self) -> u64 {
        self.sessions
            .iter()
            .filter(|session| !session.is_text_chat)
            .map(|session| session.active_ms)
            .sum()
    }

    fn average_answer_words(&self) -> Option<f64> {
        let samples: Vec<AnswerSample> = self
            .answers()
            .map(|answer| AnswerSample {
                transcript: answer.clone(),
                duration_ms: None,
                is_typed: true,
            })
            .collect();
        SessionStats::from_answers(&samples)
            .average_answer_words()
            .map(one_decimal)
    }
}

fn weeks(data: &ProgressData) -> Vec<Week<'_>> {
    let mut weeks: Vec<Week> = (0..WEEKS)
        .map(|_| Week {
            sessions: Vec::new(),
        })
        .collect();
    for session in &data.sessions {
        if session.weeks_ago < WEEKS {
            weeks[WEEKS - 1 - session.weeks_ago].sessions.push(session);
        }
    }
    weeks
}

fn series<T>(weeks: &[Week], value: impl Fn(usize, &Week) -> Option<T>) -> Vec<Option<T>> {
    weeks
        .iter()
        .enumerate()
        .map(|(index, week)| {
            if week.is_empty() {
                None
            } else {
                value(index, week)
            }
        })
        .collect()
}

fn week_index_by_session(weeks: &[Week]) -> HashMap<u64, usize> {
    weeks
        .iter()
        .enumerate()
        .flat_map(|(index, week)| week.sessions.iter().map(move |session| (session.id, index)))
        .collect()
}

fn mistake_series(
    data: &ProgressData,
    weeks: &[Week],
    week_of: &HashMap<u64, usize>,
) -> Vec<Option<f64>> {
    let mut counts = [0usize; WEEKS];
    for event in &data.mistakes {
        if let Some(&index) = week_of.get(&event.session_id) {
            counts[index] += 1;
        }
    }
    series(weeks, |index, week| {
        let words = week.words();
        (words > 0).then(|| one_decimal(rate(counts[index], words)))
    })
}

fn own_speech(
    data: &ProgressData,
    weeks: &[Week],
    week_of: &HashMap<u64, usize>,
) -> OwnSpeechTrend {
    let mut phrases: Vec<BTreeSet<&str>> = vec![BTreeSet::new(); WEEKS];
    for own_use in &data.own_uses {
        if let Some(&index) = week_of.get(&own_use.session_id) {
            phrases[index].insert(&own_use.phrase);
        }
    }
    let per_week = series(weeks, |index, _| {
        Some(u32::try_from(phrases[index].len()).unwrap_or(u32::MAX))
    });
    OwnSpeechTrend {
        per_week,
        latest: latest_own_uses(data),
    }
}

fn latest_own_uses(data: &ProgressData) -> Vec<OwnSpeechExample> {
    let date_of: HashMap<u64, &str> = data
        .sessions
        .iter()
        .map(|session| (session.id, session.started_on.as_str()))
        .collect();
    let mut uses: Vec<_> = data
        .own_uses
        .iter()
        .filter(|own_use| date_of.contains_key(&own_use.session_id))
        .collect();
    uses.sort_by(|a, b| {
        b.session_id
            .cmp(&a.session_id)
            .then_with(|| a.phrase.cmp(&b.phrase))
    });
    let mut seen = BTreeSet::new();
    uses.into_iter()
        .filter(|own_use| seen.insert(own_use.phrase.as_str()))
        .take(LATEST_OWN_USES)
        .map(|own_use| OwnSpeechExample {
            phrase: own_use.phrase.clone(),
            date: date_of[&own_use.session_id].to_string(),
        })
        .collect()
}

fn habit_trends(data: &ProgressData, weeks: &[Week]) -> Vec<HabitTrend> {
    let mut sessions: Vec<&ProgressSession> = data.sessions.iter().collect();
    sessions.sort_by_key(|session| session.id);
    let texts: Vec<String> = sessions
        .iter()
        .map(|session| session.answers.join(" "))
        .collect();
    let week_texts: Vec<String> = weeks.iter().map(Week::text).collect();
    top_habits(&texts)
        .into_iter()
        .map(|habit| HabitTrend {
            per_100_words: series(weeks, |index, _| habit.rate_in(&week_texts[index])),
            word: habit.word,
        })
        .collect()
}

fn shown_crutches(data: &ProgressData) -> Vec<&CrutchTargetRow> {
    let (mut done, active): (Vec<&CrutchTargetRow>, Vec<&CrutchTargetRow>) =
        data.crutches.iter().partition(|row| row.done_on.is_some());
    done.sort_by(|a, b| {
        b.done_on
            .cmp(&a.done_on)
            .then_with(|| b.from_session_id.cmp(&a.from_session_id))
    });
    active.into_iter().chain(done).take(MAX_CRUTCHES).collect()
}

fn calm_conversations(data: &ProgressData, row: &CrutchTargetRow) -> u32 {
    if row.done_on.is_some() {
        return CALM_NEEDED;
    }
    let mut after: Vec<&ProgressSession> = data
        .sessions
        .iter()
        .filter(|session| session.id > row.from_session_id)
        .collect();
    after.sort_by_key(|session| session.id);
    let counts: Vec<(u32, usize)> = after
        .iter()
        .map(|session| {
            (
                uses_in_answers(&session.answers, &row.phrase),
                words_in_answers(&session.answers),
            )
        })
        .collect();
    calm_streak(&counts)
}

fn crutch_trends(data: &ProgressData, weeks: &[Week]) -> Vec<CrutchTrend> {
    let week_answers: Vec<Vec<String>> = weeks
        .iter()
        .map(|week| week.answers().cloned().collect())
        .collect();
    shown_crutches(data)
        .into_iter()
        .map(|row| CrutchTrend {
            phrase: row.phrase.clone(),
            replacement: row.replacement.clone(),
            per_100_words: series(weeks, |index, _| {
                let words = words_in_answers(&week_answers[index]);
                (words >= MIN_WEEK_WORDS).then(|| {
                    let uses = uses_in_answers(&week_answers[index], &row.phrase);
                    one_decimal(rate(uses as usize, words))
                })
            }),
            is_done: row.done_on.is_some(),
            done_on: row.done_on.clone(),
            calm_conversations: calm_conversations(data, row),
            calm_needed: CALM_NEEDED,
        })
        .collect()
}

pub fn summarise(data: &ProgressData) -> Progress {
    let weeks = weeks(data);
    let week_of = week_index_by_session(&weeks);
    let (improved, recurring) = rule_changes(data, &weeks, &week_of);
    Progress {
        week_starts: data.week_starts.clone(),
        mistakes: MistakeTrend {
            per_100_words: mistake_series(data, &weeks, &week_of),
            improved,
            recurring,
        },
        own_speech: own_speech(data, &weeks, &week_of),
        habits: habit_trends(data, &weeks),
        speaking: SpeakingTrend {
            minutes: series(&weeks, |_, week| Some(rounded_minutes(week.spoken_ms()))),
            average_answer_words: series(&weeks, |_, week| week.average_answer_words()),
        },
        pace: pace_trend(
            &data.sessions,
            series(&weeks, |_, week| week_pace(week)),
            data.pace_target,
        ),
        crutches: crutch_trends(data, &weeks),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::domain::{MistakeEvent, OwnUse};

    fn session(id: u64, weeks_ago: usize, answers: &[&str]) -> ProgressSession {
        ProgressSession {
            id,
            weeks_ago,
            started_on: format!("2026-11-{id:02}"),
            active_ms: 300_000,
            is_text_chat: false,
            answers: answers.iter().map(|answer| (*answer).to_string()).collect(),
            timed_answers: Vec::new(),
        }
    }

    fn words(count: usize) -> String {
        vec!["word"; count].join(" ")
    }

    fn mistake(session_id: u64, sequence: u32, rule: &str) -> MistakeEvent {
        MistakeEvent {
            session_id,
            sequence,
            rule_key: rule.into(),
            said: format!("said {session_id}-{sequence}"),
            more_natural: format!("natural {session_id}-{sequence}"),
        }
    }

    fn data(sessions: Vec<ProgressSession>, mistakes: Vec<MistakeEvent>) -> ProgressData {
        ProgressData {
            week_starts: (0..WEEKS).map(|week| format!("week-{week}")).collect(),
            sessions,
            mistakes,
            own_uses: Vec::new(),
            correct_uses: Vec::new(),
            pace_target: 120,
            crutches: Vec::new(),
        }
    }

    #[test]
    fn weeks_without_sessions_are_gaps_in_every_series() {
        let progress = summarise(&data(vec![session(1, 0, &[&words(20)])], Vec::new()));

        assert_eq!(
            progress.mistakes.per_100_words[..WEEKS - 1],
            vec![None; WEEKS - 1]
        );
        assert_eq!(
            progress.speaking.minutes[..WEEKS - 1],
            vec![None; WEEKS - 1]
        );
        assert_eq!(
            progress.speaking.average_answer_words[..WEEKS - 1],
            vec![None; WEEKS - 1]
        );
        assert_eq!(
            progress.own_speech.per_week[..WEEKS - 1],
            vec![None; WEEKS - 1]
        );
        assert_eq!(progress.mistakes.per_100_words[WEEKS - 1], Some(0.0));
    }

    #[test]
    fn no_sessions_at_all_gives_only_gaps() {
        let progress = summarise(&data(Vec::new(), Vec::new()));

        assert_eq!(progress.mistakes.per_100_words, vec![None; WEEKS]);
        assert_eq!(progress.own_speech.per_week, vec![None; WEEKS]);
        assert!(progress.habits.is_empty());
        assert!(progress.own_speech.latest.is_empty());
        assert!(progress.mistakes.improved.is_none());
    }

    #[test]
    fn mistakes_are_counted_per_hundred_words_of_the_whole_week() {
        let sessions = vec![
            session(1, 1, &[&words(60)]),
            session(2, 1, &[&words(40)]),
            session(3, 0, &[&words(30)]),
        ];
        let mistakes = vec![
            mistake(1, 1, "articles"),
            mistake(2, 1, "articles"),
            mistake(2, 2, "prepositions"),
            mistake(3, 1, "articles"),
        ];

        let progress = summarise(&data(sessions, mistakes));

        assert_eq!(progress.mistakes.per_100_words[WEEKS - 2], Some(3.0));
        assert_eq!(progress.mistakes.per_100_words[WEEKS - 1], Some(3.3));
    }

    #[test]
    fn a_week_with_a_session_but_no_words_is_a_gap_not_a_zero() {
        let progress = summarise(&data(vec![session(1, 0, &[""])], Vec::new()));

        assert_eq!(progress.mistakes.per_100_words[WEEKS - 1], None);
    }

    #[test]
    fn sessions_older_than_the_window_are_ignored() {
        let progress = summarise(&data(vec![session(1, WEEKS, &[&words(10)])], Vec::new()));

        assert_eq!(progress.speaking.minutes, vec![None; WEEKS]);
    }

    #[test]
    fn speaking_minutes_leave_text_chat_out_and_answers_average_over_all() {
        let mut typed = session(2, 0, &[&words(10)]);
        typed.is_text_chat = true;
        let sessions = vec![session(1, 0, &[&words(20), &words(10)]), typed];

        let progress = summarise(&data(sessions, Vec::new()));

        assert_eq!(progress.speaking.minutes[WEEKS - 1], Some(5));
        assert_eq!(
            progress.speaking.average_answer_words[WEEKS - 1],
            Some(13.3)
        );
    }

    #[test]
    fn own_speech_counts_each_phrase_once_per_week_and_lists_the_latest_three() {
        let mut input = data(
            vec![
                session(1, 1, &[&words(10)]),
                session(2, 0, &[&words(10)]),
                session(3, 0, &[&words(10)]),
            ],
            Vec::new(),
        );
        for (session_id, phrase) in [
            (1, "figure out"),
            (2, "figure out"),
            (3, "figure out"),
            (3, "most of"),
            (3, "carry on"),
            (2, "get along"),
        ] {
            input.own_uses.push(OwnUse {
                session_id,
                phrase: phrase.into(),
            });
        }

        let progress = summarise(&input);

        assert_eq!(progress.own_speech.per_week[WEEKS - 2], Some(1));
        assert_eq!(progress.own_speech.per_week[WEEKS - 1], Some(4));
        let latest: Vec<(&str, &str)> = progress
            .own_speech
            .latest
            .iter()
            .map(|example| (example.phrase.as_str(), example.date.as_str()))
            .collect();
        assert_eq!(
            latest,
            [
                ("carry on", "2026-11-03"),
                ("figure out", "2026-11-03"),
                ("most of", "2026-11-03")
            ]
        );
    }

    #[test]
    fn a_week_with_sessions_and_no_own_use_is_zero() {
        let progress = summarise(&data(vec![session(1, 0, &[&words(10)])], Vec::new()));

        assert_eq!(progress.own_speech.per_week[WEEKS - 1], Some(0));
    }

    #[test]
    fn habits_follow_the_existing_rate_per_week_and_short_weeks_are_gaps() {
        let very = |count: usize, total: usize| {
            let parts = vec!["very"; count];
            let filler: Vec<String> = (0..total - count).map(|n| format!("w{}", n % 5)).collect();
            format!("{} {}", parts.join(" "), filler.join(" "))
        };
        let sessions = vec![
            session(1, 3, &[&very(4, 100)]),
            session(2, 2, &[&very(3, 100)]),
            session(3, 1, &[&very(1, 100)]),
            session(4, 0, &[&very(1, 20)]),
        ];

        let progress = summarise(&data(sessions, Vec::new()));

        let trend = &progress.habits[0];
        assert_eq!(trend.word, "very");
        assert_eq!(trend.per_100_words[WEEKS - 4], Some(4.0));
        assert_eq!(trend.per_100_words[WEEKS - 3], Some(3.0));
        assert_eq!(trend.per_100_words[WEEKS - 2], Some(1.0));
        assert_eq!(trend.per_100_words[WEEKS - 1], None);
        assert_eq!(trend.per_100_words[0], None);
    }

    fn row(phrase: &str, from: u64, done_on: Option<&str>) -> CrutchTargetRow {
        CrutchTargetRow {
            phrase: phrase.into(),
            replacement: format!("instead of {phrase}"),
            from_session_id: from,
            done_on: done_on.map(str::to_string),
        }
    }

    fn crutch_data(sessions: Vec<ProgressSession>, rows: Vec<CrutchTargetRow>) -> ProgressData {
        ProgressData {
            crutches: rows,
            ..data(sessions, Vec::new())
        }
    }

    fn saying(id: u64, weeks_ago: usize, uses: usize, words: usize) -> ProgressSession {
        let mut answers = vec!["a little bit".to_string(); uses];
        answers.push(words_of(words.saturating_sub(uses * 3)));
        session(
            id,
            weeks_ago,
            &answers.iter().map(String::as_str).collect::<Vec<_>>(),
        )
    }

    fn words_of(count: usize) -> String {
        (0..count)
            .map(|n| format!("w{n}"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[test]
    fn a_crutch_is_counted_per_hundred_words_of_the_week_and_thin_weeks_are_gaps() {
        let sessions = vec![
            saying(1, 2, 6, 100),
            saying(2, 1, 2, 40),
            saying(3, 0, 3, 120),
            saying(4, 0, 1, 80),
        ];

        let progress = summarise(&crutch_data(sessions, vec![row("a little bit", 0, None)]));

        let trend = &progress.crutches[0];
        assert_eq!(trend.phrase, "a little bit");
        assert_eq!(trend.replacement, "instead of a little bit");
        assert_eq!(trend.per_100_words[WEEKS - 3], Some(6.0));
        assert_eq!(trend.per_100_words[WEEKS - 2], None);
        assert_eq!(trend.per_100_words[WEEKS - 1], Some(2.0));
        assert_eq!(trend.per_100_words[0], None);
        assert!(!trend.is_done);
        assert_eq!(trend.done_on, None);
        assert_eq!(trend.calm_needed, 3);
    }

    #[test]
    fn the_calm_conversations_of_the_active_target_count_after_it_was_chosen() {
        let sessions = vec![
            saying(1, 2, 6, 100),
            saying(2, 1, 0, 100),
            saying(3, 1, 1, 100),
            saying(4, 0, 0, 20),
        ];

        let progress = summarise(&crutch_data(sessions, vec![row("a little bit", 1, None)]));

        assert_eq!(progress.crutches[0].calm_conversations, 2);
    }

    #[test]
    fn a_done_target_shows_a_full_streak_and_its_date() {
        let sessions = vec![saying(1, 0, 6, 100)];

        let progress = summarise(&crutch_data(
            sessions,
            vec![row("a little bit", 0, Some("2026-11-20"))],
        ));

        let trend = &progress.crutches[0];
        assert!(trend.is_done);
        assert_eq!(trend.done_on.as_deref(), Some("2026-11-20"));
        assert_eq!(trend.calm_conversations, 3);
    }

    #[test]
    fn the_active_target_comes_first_then_done_ones_newest_first_three_at_most() {
        let rows = vec![
            row("one", 1, Some("2026-10-01")),
            row("two", 2, Some("2026-11-01")),
            row("three", 3, Some("2026-09-01")),
            row("four", 4, None),
        ];

        let progress = summarise(&crutch_data(Vec::new(), rows));

        let phrases: Vec<&str> = progress
            .crutches
            .iter()
            .map(|trend| trend.phrase.as_str())
            .collect();
        assert_eq!(phrases, ["four", "two", "one"]);
    }

    #[test]
    fn without_targets_there_are_no_crutch_trends() {
        assert!(summarise(&data(vec![saying(1, 0, 6, 100)], Vec::new()))
            .crutches
            .is_empty());
    }
}
