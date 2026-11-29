use serde::Serialize;

const DAY_MS: i64 = 86_400_000;
pub const RECENT_ANSWER_DAYS: i64 = 14;
pub const RETOLD_SKIP_DAYS: i64 = 7;
const SHORT_ANSWER_WORDS: usize = 20;
const MIN_QUESTION_WORDS: usize = 5;
const MAX_RECENT_CANDIDATES: usize = 6;
const MAX_ITEMS_PER_FIELD: usize = 3;

const PROMPTS: &[&str] = &[
    "Tell me about a bug you chased recently.",
    "Tell me about a trip that did not go to plan.",
    "Tell me about a person who taught you something important.",
    "Tell me about the best meal you have had lately.",
    "Tell me about a decision at work that you would make differently now.",
    "Tell me about a place you go to think.",
    "Tell me about something you learned the hard way.",
    "Tell me about a tool or habit that changed how you work.",
    "Tell me about a day that surprised you.",
    "Tell me about a project you are proud of.",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnsweredQuestion {
    pub answered_at: i64,
    pub question: String,
    pub answer: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RetellProfile {
    pub role: String,
    pub stack: String,
    pub interests: String,
}

#[derive(Debug, Clone, Default)]
pub struct PromptInputs {
    pub answers: Vec<AnsweredQuestion>,
    pub profile: RetellProfile,
    pub retold: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RetellPromptSource {
    Conversation { answered_at: i64 },
    Profile,
    Fixed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct RetellPrompt {
    pub text: String,
    pub source: RetellPromptSource,
}

fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

fn from_conversation(answers: &[AnsweredQuestion]) -> Vec<RetellPrompt> {
    let mut short: Vec<&AnsweredQuestion> = answers
        .iter()
        .filter(|item| {
            let words = word_count(&item.answer);
            (1..SHORT_ANSWER_WORDS).contains(&words)
                && word_count(&item.question) >= MIN_QUESTION_WORDS
        })
        .collect();
    short.sort_by_key(|item| std::cmp::Reverse(item.answered_at));
    let mut seen: Vec<&str> = Vec::new();
    let mut prompts = Vec::new();
    for item in short {
        let question = item.question.trim();
        if seen.contains(&question) {
            continue;
        }
        seen.push(question);
        prompts.push(RetellPrompt {
            text: format!("Earlier you were asked: {question} Tell me the whole story."),
            source: RetellPromptSource::Conversation {
                answered_at: item.answered_at,
            },
        });
        if prompts.len() == MAX_RECENT_CANDIDATES {
            break;
        }
    }
    prompts
}

fn items(field: &str) -> impl Iterator<Item = &str> {
    field
        .split([',', ';', '\n'])
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .take(MAX_ITEMS_PER_FIELD)
}

fn from_profile(profile: &RetellProfile) -> Vec<RetellPrompt> {
    let role = profile.role.trim();
    let mut texts = Vec::new();
    if !role.is_empty() {
        texts.push(format!(
            "Tell me about your role, {role}, and a typical day in it."
        ));
    }
    texts.extend(
        items(&profile.stack).map(|item| format!("Explain how {item} works to a new colleague.")),
    );
    texts.extend(items(&profile.interests).map(|item| {
        format!("Tell me about {item}: what draws you to it and how you got started.")
    }));
    texts
        .into_iter()
        .map(|text| RetellPrompt {
            text,
            source: RetellPromptSource::Profile,
        })
        .collect()
}

fn fixed(day: usize) -> Vec<RetellPrompt> {
    (0..PROMPTS.len())
        .map(|step| RetellPrompt {
            text: PROMPTS[(day + step) % PROMPTS.len()].to_string(),
            source: RetellPromptSource::Fixed,
        })
        .collect()
}

pub fn candidates(now_ms: i64, inputs: &PromptInputs) -> Vec<RetellPrompt> {
    let day = usize::try_from(now_ms.max(0) / DAY_MS).unwrap_or(0);
    let all: Vec<RetellPrompt> = from_conversation(&inputs.answers)
        .into_iter()
        .chain(from_profile(&inputs.profile))
        .chain(fixed(day))
        .collect();
    let fresh: Vec<RetellPrompt> = all
        .iter()
        .filter(|prompt| !inputs.retold.contains(&prompt.text))
        .cloned()
        .collect();
    if fresh.is_empty() {
        all
    } else {
        fresh
    }
}

/// Recent short answers first, then the profile, then the fixed list started on this day's prompt;
/// `offset` walks the list each time the learner asks for another.
pub fn prompt_for(now_ms: i64, offset: u32, inputs: &PromptInputs) -> RetellPrompt {
    let list = candidates(now_ms, inputs);
    let index = usize::try_from(offset).unwrap_or(0) % list.len();
    list[index].clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 20 * DAY_MS;

    fn answered(days_ago: i64, question: &str, answer: &str) -> AnsweredQuestion {
        AnsweredQuestion {
            answered_at: NOW - days_ago * DAY_MS,
            question: question.into(),
            answer: answer.into(),
        }
    }

    fn inputs(answers: Vec<AnsweredQuestion>) -> PromptInputs {
        PromptInputs {
            answers,
            ..PromptInputs::default()
        }
    }

    fn texts(inputs: &PromptInputs) -> Vec<String> {
        candidates(NOW, inputs)
            .into_iter()
            .map(|prompt| prompt.text)
            .collect()
    }

    #[test]
    fn the_same_day_and_offset_give_the_same_prompt() {
        let none = PromptInputs::default();
        assert_eq!(
            prompt_for(5 * DAY_MS, 2, &none),
            prompt_for(5 * DAY_MS + 1_000, 2, &none)
        );
    }

    #[test]
    fn empty_data_gives_only_the_fixed_list_started_on_the_day() {
        let none = PromptInputs::default();
        let list = candidates(5 * DAY_MS, &none);
        assert_eq!(list.len(), PROMPTS.len());
        assert!(list.iter().all(|p| p.source == RetellPromptSource::Fixed));
        assert_eq!(list[0].text, PROMPTS[5]);
        assert_ne!(candidates(6 * DAY_MS, &none)[0], list[0]);
    }

    #[test]
    fn offsets_wrap_around_the_whole_list() {
        let none = PromptInputs::default();
        let count = u32::try_from(PROMPTS.len()).unwrap();
        assert_eq!(prompt_for(0, 0, &none), prompt_for(0, count, &none));
        assert_ne!(prompt_for(0, 0, &none), prompt_for(0, 1, &none));
    }

    #[test]
    fn a_short_answer_becomes_its_question_framed_as_a_story() {
        let data = inputs(vec![answered(
            2,
            "What was the hardest part of your week?",
            "Meetings mostly.",
        )]);
        let first = prompt_for(NOW, 0, &data);
        assert_eq!(
            first.text,
            "Earlier you were asked: What was the hardest part of your week? Tell me the whole story."
        );
        assert_eq!(
            first.source,
            RetellPromptSource::Conversation {
                answered_at: NOW - 2 * DAY_MS
            }
        );
    }

    #[test]
    fn long_empty_and_too_short_question_answers_are_skipped() {
        let long = "word ".repeat(30);
        let data = inputs(vec![
            answered(1, "What was the hardest part of your week?", &long),
            answered(1, "What was the hardest part of your week?", "  "),
            answered(1, "Why?", "Because."),
        ]);
        assert_eq!(texts(&data).len(), PROMPTS.len());
    }

    #[test]
    fn recent_answers_come_most_recent_first_and_a_repeated_question_once() {
        let data = inputs(vec![
            answered(5, "What did you build at work lately?", "A form."),
            answered(1, "Where would you like to travel next?", "Japan."),
            answered(3, "What did you build at work lately?", "A table."),
        ]);
        let list = candidates(NOW, &data);
        assert!(list[0].text.contains("travel next"));
        assert!(list[1].text.contains("build at work"));
        assert_eq!(
            list[1].source,
            RetellPromptSource::Conversation {
                answered_at: NOW - 3 * DAY_MS
            }
        );
        assert_eq!(list.len(), PROMPTS.len() + 2);
    }

    #[test]
    fn the_profile_fills_templates() {
        let data = PromptInputs {
            profile: RetellProfile {
                role: "backend developer".into(),
                stack: "Rust, Postgres".into(),
                interests: "climbing".into(),
            },
            ..PromptInputs::default()
        };
        let list = texts(&data);
        assert_eq!(
            list[..4],
            [
                "Tell me about your role, backend developer, and a typical day in it.",
                "Explain how Rust works to a new colleague.",
                "Explain how Postgres works to a new colleague.",
                "Tell me about climbing: what draws you to it and how you got started.",
            ]
        );
    }

    #[test]
    fn conversation_prompts_precede_profile_prompts() {
        let data = PromptInputs {
            answers: vec![answered(
                1,
                "Where would you like to travel next?",
                "Japan.",
            )],
            profile: RetellProfile {
                role: "tester".into(),
                ..RetellProfile::default()
            },
            retold: vec![],
        };
        let list = candidates(NOW, &data);
        assert!(matches!(
            list[0].source,
            RetellPromptSource::Conversation { .. }
        ));
        assert_eq!(list[1].source, RetellPromptSource::Profile);
        assert_eq!(list[2].source, RetellPromptSource::Fixed);
    }

    #[test]
    fn a_recently_retold_prompt_is_skipped() {
        let mut data = inputs(vec![answered(
            1,
            "Where would you like to travel next?",
            "Japan.",
        )]);
        let first = prompt_for(NOW, 0, &data).text;
        data.retold = vec![first.clone()];
        assert!(!texts(&data).contains(&first));
        assert_eq!(texts(&data).len(), PROMPTS.len());
    }

    #[test]
    fn when_everything_was_retold_the_list_is_kept() {
        let data = PromptInputs {
            retold: PROMPTS.iter().map(ToString::to_string).collect(),
            ..PromptInputs::default()
        };
        assert_eq!(texts(&data).len(), PROMPTS.len());
    }
}
