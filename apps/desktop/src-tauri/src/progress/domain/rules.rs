use super::{
    weekly::Week, CorrectUse, CorrectUseSource, MistakeEvent, ProgressData, RuleAfter, RuleChange,
    RuleExample, MIN_EARLIER_MISTAKES, MIN_RECURRING_WEEKS, WEEKS,
};
use crate::learning::habits::{one_decimal, rate};
use crate::mistakes::RuleKey;
use std::collections::{BTreeMap, BTreeSet, HashMap};

const HALF: usize = WEEKS / 2;
const MAX_AFTER_CHARS: usize = 220;

struct RuleHistory<'a> {
    title: &'static str,
    occurrences: Vec<(usize, &'a MistakeEvent)>,
}

impl RuleHistory<'_> {
    fn count_between(&self, from: usize, to: usize) -> usize {
        self.occurrences
            .iter()
            .filter(|(week, _)| (from..to).contains(week))
            .count()
    }

    fn weeks_seen(&self) -> usize {
        self.occurrences
            .iter()
            .map(|(week, _)| *week)
            .collect::<BTreeSet<_>>()
            .len()
    }
}

struct Halves {
    earlier_words: usize,
    recent_words: usize,
}

impl Halves {
    fn of(weeks: &[Week]) -> Self {
        let words = |range: std::ops::Range<usize>| weeks[range].iter().map(Week::words).sum();
        Self {
            earlier_words: words(0..HALF),
            recent_words: words(HALF..WEEKS),
        }
    }

    fn earlier_rate(&self, history: &RuleHistory) -> f64 {
        per_100_words(history.count_between(0, HALF), self.earlier_words)
    }

    fn recent_rate(&self, history: &RuleHistory) -> f64 {
        per_100_words(history.count_between(HALF, WEEKS), self.recent_words)
    }

    fn comparable(&self) -> bool {
        self.earlier_words > 0 && self.recent_words > 0
    }
}

fn per_100_words(count: usize, words: usize) -> f64 {
    if words == 0 {
        0.0
    } else {
        one_decimal(rate(count, words))
    }
}

fn histories<'a>(
    data: &'a ProgressData,
    week_of: &HashMap<u64, usize>,
) -> BTreeMap<&'a str, RuleHistory<'a>> {
    let mut histories: BTreeMap<&str, RuleHistory> = BTreeMap::new();
    for event in &data.mistakes {
        let (Some(rule), Some(&week)) = (
            RuleKey::parse(&event.rule_key).filter(|rule| rule.counts_as_back_again()),
            week_of.get(&event.session_id),
        ) else {
            continue;
        };
        histories
            .entry(&event.rule_key)
            .or_insert_with(|| RuleHistory {
                title: rule.info().title,
                occurrences: Vec::new(),
            })
            .occurrences
            .push((week, event));
    }
    for history in histories.values_mut() {
        history
            .occurrences
            .sort_by_key(|(_, event)| (event.session_id, event.sequence));
    }
    histories
}

fn change(
    data: &ProgressData,
    halves: &Halves,
    history: &RuleHistory,
    example: &MistakeEvent,
) -> RuleChange {
    let date = data
        .sessions
        .iter()
        .find(|session| session.id == example.session_id)
        .map(|session| session.started_on.clone())
        .unwrap_or_default();
    RuleChange {
        title: history.title.to_string(),
        earlier_per_100_words: halves.earlier_rate(history),
        recent_per_100_words: halves.recent_rate(history),
        weeks_seen: u32::try_from(history.weeks_seen()).unwrap_or(u32::MAX),
        example: RuleExample {
            said: example.said.clone(),
            more_natural: example.more_natural.clone(),
            date,
        },
        after: None,
    }
}

fn excerpt(text: &str) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= MAX_AFTER_CHARS {
        return flat;
    }
    let cut: String = flat.chars().take(MAX_AFTER_CHARS).collect();
    let words = cut.rsplit_once(' ').map_or(cut.as_str(), |(head, _)| head);
    format!("{}…", words.trim_end_matches([',', ';', ':', ' ']))
}

fn latest_after(
    uses: &[CorrectUse],
    rule_key: &str,
    source: CorrectUseSource,
    before_date: &str,
) -> Option<RuleAfter> {
    uses.iter()
        .rev()
        .find(|used| {
            used.rule_key == rule_key
                && used.source == source
                && used.date.as_str() > before_date
                && !used.text.trim().is_empty()
        })
        .map(|used| RuleAfter {
            said: excerpt(&used.text),
            date: used.date.clone(),
        })
}

fn after_answer(uses: &[CorrectUse], rule_key: &str, before_date: &str) -> Option<RuleAfter> {
    latest_after(uses, rule_key, CorrectUseSource::SteeredAnswer, before_date).or_else(|| {
        latest_after(
            uses,
            rule_key,
            CorrectUseSource::PracticeAttempt,
            before_date,
        )
    })
}

fn most_improved<'a>(
    histories: &'a BTreeMap<&str, RuleHistory<'a>>,
    halves: &Halves,
) -> Option<(&'a str, &'a RuleHistory<'a>)> {
    if !halves.comparable() {
        return None;
    }
    let mut best: Option<(f64, &str, &RuleHistory)> = None;
    for (key, history) in histories {
        let drop = halves.earlier_rate(history) - halves.recent_rate(history);
        let qualifies = history.count_between(0, HALF) >= MIN_EARLIER_MISTAKES && drop > 0.0;
        if qualifies && best.is_none_or(|(best_drop, _, _)| drop > best_drop) {
            best = Some((drop, key, history));
        }
    }
    best.map(|(_, key, history)| (key, history))
}

fn most_recurring<'a>(
    histories: &'a BTreeMap<&str, RuleHistory<'a>>,
    except: Option<&str>,
) -> Option<&'a RuleHistory<'a>> {
    let mut best: Option<&RuleHistory> = None;
    for (key, history) in histories {
        let qualifies = Some(*key) != except && history.weeks_seen() >= MIN_RECURRING_WEEKS;
        let beats = |other: &RuleHistory| {
            (history.weeks_seen(), history.occurrences.len())
                > (other.weeks_seen(), other.occurrences.len())
        };
        if qualifies && best.is_none_or(beats) {
            best = Some(history);
        }
    }
    best
}

pub(super) fn rule_changes(
    data: &ProgressData,
    weeks: &[Week],
    week_of: &HashMap<u64, usize>,
) -> (Option<RuleChange>, Option<RuleChange>) {
    let histories = histories(data, week_of);
    let halves = Halves::of(weeks);
    let improved = most_improved(&histories, &halves);
    let improved_change = improved.and_then(|(key, history)| {
        let first = history.occurrences.first()?;
        let mut improved = change(data, &halves, history, first.1);
        improved.after = after_answer(&data.correct_uses, key, &improved.example.date);
        Some(improved)
    });
    let recurring = most_recurring(&histories, improved.map(|(key, _)| key)).and_then(|history| {
        let last = history.occurrences.last()?;
        Some(change(data, &halves, history, last.1))
    });
    (improved_change, recurring)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::domain::{summarise, ProgressSession};

    fn session(id: u64, weeks_ago: usize, word_count: usize) -> ProgressSession {
        ProgressSession {
            id,
            weeks_ago,
            started_on: format!("2026-11-{id:02}"),
            active_ms: 0,
            is_text_chat: false,
            answers: vec![vec!["word"; word_count].join(" ")],
            timed_answers: Vec::new(),
        }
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
            week_starts: Vec::new(),
            sessions,
            mistakes,
            own_uses: Vec::new(),
            correct_uses: Vec::new(),
            pace_target: 120,
            crutches: Vec::new(),
            connectors: Vec::new(),
        }
    }

    fn correct(rule: &str, source: CorrectUseSource, date: &str, text: &str) -> CorrectUse {
        CorrectUse {
            rule_key: rule.into(),
            source,
            date: date.into(),
            text: text.into(),
        }
    }

    fn improved_with(uses: Vec<CorrectUse>) -> RuleChange {
        let sessions = vec![session(1, 7, 100), session(2, 0, 100)];
        let mistakes = vec![mistake(1, 1, "articles"), mistake(1, 2, "articles")];
        let mut progress = data(sessions, mistakes);
        progress.correct_uses = uses;
        summarise(&progress).mistakes.improved.unwrap()
    }

    #[test]
    fn a_steered_clean_answer_is_the_after_and_beats_a_practice_attempt() {
        let improved = improved_with(vec![
            correct(
                "articles",
                CorrectUseSource::PracticeAttempt,
                "2026-11-20",
                "I bought a car.",
            ),
            correct(
                "articles",
                CorrectUseSource::SteeredAnswer,
                "2026-11-05",
                "Older answer.",
            ),
            correct(
                "articles",
                CorrectUseSource::SteeredAnswer,
                "2026-11-09",
                "I saw a film.",
            ),
        ]);

        let after = improved.after.unwrap();

        assert_eq!(after.said, "I saw a film.");
        assert_eq!(after.date, "2026-11-09");
    }

    #[test]
    fn a_practice_attempt_is_the_after_when_no_steered_answer_exists() {
        let improved = improved_with(vec![
            correct(
                "articles",
                CorrectUseSource::PracticeAttempt,
                "2026-11-20",
                "I bought a car.",
            ),
            correct(
                "prepositions",
                CorrectUseSource::SteeredAnswer,
                "2026-11-21",
                "Other rule.",
            ),
        ]);

        assert_eq!(improved.after.unwrap().said, "I bought a car.");
    }

    #[test]
    fn without_a_later_correct_use_there_is_no_after() {
        let none = improved_with(Vec::new());
        let too_early = improved_with(vec![correct(
            "articles",
            CorrectUseSource::SteeredAnswer,
            "2026-11-01",
            "Same day as the mistake.",
        )]);

        assert!(none.after.is_none());
        assert!(too_early.after.is_none());
    }

    #[test]
    fn a_long_answer_is_cut_at_a_word_and_a_blank_one_is_ignored() {
        let long = "word ".repeat(100);
        let improved = improved_with(vec![
            correct(
                "articles",
                CorrectUseSource::SteeredAnswer,
                "2026-11-09",
                "   ",
            ),
            correct(
                "articles",
                CorrectUseSource::PracticeAttempt,
                "2026-11-10",
                &long,
            ),
        ]);

        let said = improved.after.unwrap().said;

        assert!(said.ends_with("word…"));
        assert!(said.chars().count() <= MAX_AFTER_CHARS + 1);
    }

    #[test]
    fn the_rule_that_dropped_most_is_improved_and_shows_its_earliest_example() {
        let sessions = vec![session(1, 7, 100), session(2, 6, 100), session(3, 0, 100)];
        let mistakes = vec![
            mistake(1, 1, "articles"),
            mistake(1, 2, "articles"),
            mistake(2, 1, "articles"),
            mistake(1, 3, "prepositions"),
            mistake(2, 2, "prepositions"),
            mistake(3, 1, "prepositions"),
        ];

        let improved = summarise(&data(sessions, mistakes))
            .mistakes
            .improved
            .unwrap();

        assert_eq!(improved.title, "Articles");
        assert_eq!(improved.earlier_per_100_words, 1.5);
        assert_eq!(improved.recent_per_100_words, 0.0);
        assert_eq!(improved.example.said, "said 1-1");
        assert_eq!(improved.example.more_natural, "natural 1-1");
        assert_eq!(improved.example.date, "2026-11-01");
    }

    #[test]
    fn a_rule_that_did_not_drop_or_has_too_few_earlier_mistakes_is_not_improved() {
        let sessions = vec![session(1, 7, 100), session(2, 0, 100)];
        let steady = vec![
            mistake(1, 1, "articles"),
            mistake(1, 2, "articles"),
            mistake(2, 1, "articles"),
            mistake(2, 2, "articles"),
        ];
        let single = vec![mistake(1, 1, "prepositions")];

        assert!(summarise(&data(sessions.clone(), steady))
            .mistakes
            .improved
            .is_none());
        assert!(summarise(&data(sessions, single))
            .mistakes
            .improved
            .is_none());
    }

    #[test]
    fn nothing_is_improved_while_one_half_has_no_words() {
        let sessions = vec![session(1, 7, 100)];
        let mistakes = vec![mistake(1, 1, "articles"), mistake(1, 2, "articles")];

        assert!(summarise(&data(sessions, mistakes))
            .mistakes
            .improved
            .is_none());
    }

    #[test]
    fn the_rule_seen_in_most_weeks_keeps_coming_back_with_its_latest_example() {
        let sessions = vec![session(1, 5, 50), session(2, 3, 50), session(3, 1, 50)];
        let mistakes = vec![
            mistake(1, 1, "word_order"),
            mistake(2, 1, "word_order"),
            mistake(3, 1, "word_order"),
            mistake(3, 2, "word_order"),
            mistake(1, 2, "articles"),
            mistake(2, 2, "articles"),
        ];

        let recurring = summarise(&data(sessions, mistakes))
            .mistakes
            .recurring
            .unwrap();

        assert_eq!(recurring.title, "Word order");
        assert_eq!(recurring.weeks_seen, 3);
        assert_eq!(recurring.example.said, "said 3-2");
        assert_eq!(recurring.example.date, "2026-11-03");
    }

    #[test]
    fn a_rule_in_fewer_than_three_weeks_or_the_something_else_bucket_never_recurs() {
        let sessions = vec![session(1, 5, 50), session(2, 3, 50), session(3, 1, 50)];
        let mistakes = vec![
            mistake(1, 1, "articles"),
            mistake(2, 1, "articles"),
            mistake(1, 2, "other"),
            mistake(2, 2, "other"),
            mistake(3, 2, "other"),
        ];

        assert!(summarise(&data(sessions, mistakes))
            .mistakes
            .recurring
            .is_none());
    }

    #[test]
    fn the_improved_rule_is_not_also_named_as_recurring() {
        let sessions = vec![
            session(1, 7, 100),
            session(2, 5, 100),
            session(3, 3, 100),
            session(4, 0, 300),
        ];
        let mistakes = vec![
            mistake(1, 1, "articles"),
            mistake(1, 2, "articles"),
            mistake(2, 1, "articles"),
            mistake(3, 1, "articles"),
            mistake(4, 1, "word_order"),
            mistake(1, 3, "word_order"),
            mistake(2, 3, "word_order"),
        ];

        let mistakes_trend = summarise(&data(sessions, mistakes)).mistakes;

        assert_eq!(mistakes_trend.improved.unwrap().title, "Articles");
        assert_eq!(mistakes_trend.recurring.unwrap().title, "Word order");
    }
}
