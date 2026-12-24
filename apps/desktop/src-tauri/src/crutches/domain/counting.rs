use crate::learning::normalization::word_spans;
use std::collections::{BTreeMap, BTreeSet};

pub const MIN_CHUNK_WORDS: usize = 3;
pub const MAX_CHUNK_WORDS: usize = 5;
pub const MIN_CONVERSATIONS: u32 = 3;
pub const MIN_TOTAL_USES: u32 = 6;
const KEEP_LONGER_RATIO: f64 = 0.75;
const MAX_EXAMPLE_CHARS: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversationText {
    pub session_id: u64,
    pub answers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub phrase: String,
    pub total: u32,
    pub conversations: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    pub answer_index: usize,
    pub before: String,
    pub said_phrase: String,
    pub after: String,
}

impl Example {
    pub fn sentence(&self) -> String {
        format!("{}{}{}", self.before, self.said_phrase, self.after)
    }

    pub fn with(&self, replacement: &str) -> String {
        format!("{}{}{}", self.before, replacement, self.after)
    }
}

fn tokens_of(text: &str) -> Vec<String> {
    word_spans(text).into_iter().map(|word| word.text).collect()
}

pub fn words_in(text: &str) -> usize {
    word_spans(text).len()
}

pub fn uses_in(text: &str, phrase: &str) -> u32 {
    let needle = tokens_of(phrase);
    if needle.is_empty() {
        return 0;
    }
    let count = tokens_of(text)
        .windows(needle.len())
        .filter(|window| *window == needle.as_slice())
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

pub fn uses_in_answers(answers: &[String], phrase: &str) -> u32 {
    answers.iter().map(|answer| uses_in(answer, phrase)).sum()
}

pub fn words_in_answers(answers: &[String]) -> usize {
    answers.iter().map(|answer| words_in(answer)).sum()
}

struct Tally {
    total: u32,
    conversations: BTreeSet<u64>,
}

fn is_inside(shorter: &str, longer: &str) -> bool {
    shorter != longer && format!(" {longer} ").contains(&format!(" {shorter} "))
}

fn is_dropped(candidate: &Candidate, kept: &[Candidate]) -> bool {
    kept.iter().any(|other| {
        if is_inside(&candidate.phrase, &other.phrase) {
            f64::from(other.total) >= KEEP_LONGER_RATIO * f64::from(candidate.total)
        } else if is_inside(&other.phrase, &candidate.phrase) {
            f64::from(candidate.total) < KEEP_LONGER_RATIO * f64::from(other.total)
        } else {
            false
        }
    })
}

pub fn find_candidates(conversations: &[ConversationText]) -> Vec<Candidate> {
    let mut tallies: BTreeMap<String, Tally> = BTreeMap::new();
    for conversation in conversations {
        for answer in &conversation.answers {
            let tokens = tokens_of(answer);
            for size in MIN_CHUNK_WORDS..=MAX_CHUNK_WORDS {
                for window in tokens.windows(size) {
                    let tally = tallies.entry(window.join(" ")).or_insert_with(|| Tally {
                        total: 0,
                        conversations: BTreeSet::new(),
                    });
                    tally.total += 1;
                    tally.conversations.insert(conversation.session_id);
                }
            }
        }
    }
    let kept: Vec<Candidate> = tallies
        .into_iter()
        .map(|(phrase, tally)| Candidate {
            phrase,
            total: tally.total,
            conversations: u32::try_from(tally.conversations.len()).unwrap_or(u32::MAX),
        })
        .filter(|candidate| {
            candidate.conversations >= MIN_CONVERSATIONS && candidate.total >= MIN_TOTAL_USES
        })
        .collect();
    let mut merged: Vec<Candidate> = kept
        .iter()
        .filter(|candidate| !is_dropped(candidate, &kept))
        .cloned()
        .collect();
    merged.sort_by(|a, b| b.total.cmp(&a.total).then_with(|| a.phrase.cmp(&b.phrase)));
    merged
}

fn sentence_ranges(text: &str) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut start = 0;
    for (index, c) in text.char_indices() {
        if matches!(c, '.' | '!' | '?' | ';') {
            ranges.push((start, index));
            start = index + c.len_utf8();
        }
    }
    ranges.push((start, text.len()));
    ranges
}

fn tail_on_word_boundary(text: &str, max_chars: usize) -> &str {
    let count = text.chars().count();
    if count <= max_chars {
        return text;
    }
    let start = text
        .char_indices()
        .nth(count - max_chars)
        .map_or(text.len(), |(index, _)| index);
    let is_word_start = text[..start]
        .chars()
        .next_back()
        .is_none_or(char::is_whitespace);
    if is_word_start {
        return text[start..].trim_start();
    }
    match text[start..].find(char::is_whitespace) {
        Some(gap) => text[start + gap..].trim_start(),
        None => "",
    }
}

fn head_on_word_boundary(text: &str, max_chars: usize) -> &str {
    if text.chars().count() <= max_chars {
        return text;
    }
    let end = text
        .char_indices()
        .nth(max_chars)
        .map_or(text.len(), |(index, _)| index);
    let is_word_end = text[end..].chars().next().is_none_or(char::is_whitespace);
    if is_word_end {
        return text[..end].trim_end();
    }
    match text[..end].rfind(char::is_whitespace) {
        Some(gap) => text[..gap].trim_end(),
        None => "",
    }
}

fn fitted(before: &str, said_phrase: &str, after: &str) -> (String, String) {
    let total = before.chars().count() + said_phrase.chars().count() + after.chars().count();
    if total <= MAX_EXAMPLE_CHARS {
        return (before.to_string(), after.to_string());
    }
    let (before_core, after_core) = (before.trim_end(), after.trim_start());
    let budget = MAX_EXAMPLE_CHARS.saturating_sub(said_phrase.chars().count() + 2);
    let after_len = after_core.chars().count();
    let before_budget = (budget / 2).max(budget.saturating_sub(after_len));
    let before_cut = tail_on_word_boundary(before_core, before_budget);
    let after_budget = budget.saturating_sub(before_cut.chars().count());
    let after_cut = head_on_word_boundary(after_core, after_budget);
    let spaced_before = if before_cut.is_empty() || before_core.len() == before.len() {
        before_cut.to_string()
    } else {
        format!("{before_cut} ")
    };
    let spaced_after = if after_cut.is_empty() || after_core.len() == after.len() {
        after_cut.to_string()
    } else {
        format!(" {after_cut}")
    };
    (spaced_before, spaced_after)
}

pub fn example_in(answers: &[String], phrase: &str) -> Option<Example> {
    let needle = tokens_of(phrase);
    if needle.is_empty() {
        return None;
    }
    for (answer_index, answer) in answers.iter().enumerate() {
        for (from, to) in sentence_ranges(answer) {
            let sentence = &answer[from..to];
            let words = word_spans(sentence);
            let Some(position) = words.windows(needle.len()).position(|window| {
                window
                    .iter()
                    .map(|word| word.text.as_str())
                    .eq(needle.iter().map(String::as_str))
            }) else {
                continue;
            };
            let start = words[position].start;
            let end = words[position + needle.len() - 1].end;
            let lead = sentence.len() - sentence.trim_start().len();
            let before = sentence[lead.min(start)..start].to_string();
            let said_phrase = sentence[start..end].to_string();
            let after = sentence[end..].trim_end().to_string();
            let (before, after) = fitted(&before, &said_phrase, &after);
            return Some(Example {
                answer_index,
                before,
                said_phrase,
                after,
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conversation(id: u64, answers: &[&str]) -> ConversationText {
        ConversationText {
            session_id: id,
            answers: answers.iter().map(|answer| (*answer).to_string()).collect(),
        }
    }

    fn saying(id: u64, chunk: &str, times: usize) -> ConversationText {
        ConversationText {
            session_id: id,
            answers: vec![chunk.to_string(); times],
        }
    }

    fn phrases(candidates: &[Candidate]) -> Vec<&str> {
        candidates
            .iter()
            .map(|candidate| candidate.phrase.as_str())
            .collect()
    }

    #[test]
    fn a_chunk_needs_three_conversations_and_six_uses() {
        let enough = [
            saying(1, "zebra yak wolf", 2),
            saying(2, "zebra yak wolf", 2),
            saying(3, "zebra yak wolf", 2),
        ];
        assert_eq!(phrases(&find_candidates(&enough)), ["zebra yak wolf"]);
        let two_conversations = [
            saying(1, "zebra yak wolf", 3),
            saying(2, "zebra yak wolf", 3),
            conversation(3, &["nothing here"]),
        ];
        assert!(find_candidates(&two_conversations).is_empty());
        let few_uses = [
            saying(1, "zebra yak wolf", 1),
            saying(2, "zebra yak wolf", 2),
            saying(3, "zebra yak wolf", 2),
        ];
        assert!(find_candidates(&few_uses).is_empty());
    }

    #[test]
    fn case_punctuation_and_curly_apostrophes_do_not_hide_a_chunk() {
        let loud = [
            "Don\u{2019}t you know,",
            "DON'T YOU know!",
            "don't you know?",
        ];
        let found = find_candidates(&[
            conversation(1, &loud),
            conversation(2, &loud),
            conversation(3, &loud),
        ]);
        assert_eq!(found[0].phrase, "don't you know");
        assert_eq!(found[0].total, 9);
        assert_eq!(found[0].conversations, 3);
    }

    #[test]
    fn a_chunk_never_spans_two_answers() {
        let split = ["quick brown", "fox jumps"];
        let found = find_candidates(&[
            conversation(1, &[split, split, split].concat()),
            conversation(2, &[split, split, split].concat()),
            conversation(3, &[split, split, split].concat()),
        ]);
        assert!(found.is_empty());
    }

    #[test]
    fn a_longer_chunk_nearly_as_frequent_replaces_the_shorter_one() {
        let found = find_candidates(&[
            saying(1, "when we speak about", 3),
            saying(2, "when we speak about", 3),
            saying(3, "when we speak about", 3),
        ]);
        assert_eq!(phrases(&found), ["when we speak about"]);
        assert_eq!(found[0].total, 9);
    }

    #[test]
    fn a_shorter_chunk_much_more_frequent_than_the_longer_one_stays_alone() {
        let mix = |id| {
            let mut answers = vec!["a little bit"; 4];
            answers.extend(["a little bit more"; 2]);
            conversation(id, &answers)
        };
        let found = find_candidates(&[mix(1), mix(2), mix(3)]);
        assert_eq!(phrases(&found), ["a little bit"]);
        assert_eq!(found[0].total, 18);
    }

    #[test]
    fn a_longer_chunk_at_exactly_three_quarters_still_replaces_the_shorter_one() {
        let mix = |id| {
            let mut answers = vec!["a little bit"; 1];
            answers.extend(["a little bit more"; 3]);
            conversation(id, &answers)
        };
        let found = find_candidates(&[mix(1), mix(2), mix(3)]);
        assert_eq!(phrases(&found), ["a little bit more"]);
    }

    #[test]
    fn candidates_come_most_used_first_then_alphabetically() {
        let mix = |id| {
            conversation(
                id,
                &[
                    "eta theta iota",
                    "eta theta iota",
                    "alpha beta gamma",
                    "alpha beta gamma",
                    "delta epsilon zeta",
                    "delta epsilon zeta",
                    "delta epsilon zeta",
                ],
            )
        };
        let found = find_candidates(&[mix(1), mix(2), mix(3)]);
        assert_eq!(
            phrases(&found),
            ["delta epsilon zeta", "alpha beta gamma", "eta theta iota"]
        );
    }

    #[test]
    fn every_candidate_is_kept() {
        let names: Vec<String> = (0..14).map(|n| format!("w{n} x{n} y{n}")).collect();
        let mix = |id| ConversationText {
            session_id: id,
            answers: names
                .iter()
                .flat_map(|name| [name.clone(), name.clone()])
                .collect(),
        };
        let found = find_candidates(&[mix(1), mix(2), mix(3)]);
        assert_eq!(found.len(), 14);
    }

    #[test]
    fn uses_are_counted_whole_word_case_insensitive() {
        assert_eq!(
            uses_in(
                "A little bit, a LITTLE bit. Quite alittle bit",
                "a little bit"
            ),
            2
        );
        assert_eq!(uses_in("It\u{2019}s fine, it's fine", "it's fine"), 2);
        assert_eq!(uses_in("anything", "a little bit"), 0);
        assert_eq!(uses_in("anything", ""), 0);
    }

    #[test]
    fn words_are_counted_like_the_habit_words() {
        assert_eq!(words_in("Don\u{2019}t stop, 2 words!"), 4);
        assert_eq!(words_in(""), 0);
    }

    #[test]
    fn the_example_is_the_first_sentence_with_the_phrase_as_the_learner_wrote_it() {
        let answers = vec![
            "I like cats.".to_string(),
            "Well, When we speak about food, I get hungry! Then more.".to_string(),
        ];
        let example = example_in(&answers, "when we speak about").unwrap();
        assert_eq!(example.answer_index, 1);
        assert_eq!(example.before, "Well, ");
        assert_eq!(example.said_phrase, "When we speak about");
        assert_eq!(example.after, " food, I get hungry");
        assert_eq!(
            example.with("talking about"),
            "Well, talking about food, I get hungry"
        );
        assert_eq!(
            example.sentence(),
            "Well, When we speak about food, I get hungry"
        );
    }

    #[test]
    fn no_example_without_the_phrase() {
        assert!(example_in(&["Nothing here.".to_string()], "when we speak about").is_none());
    }

    #[test]
    fn a_long_sentence_is_cut_around_the_phrase_on_word_boundaries() {
        let before = "word ".repeat(60);
        let after = " tail".repeat(60);
        let answers = vec![format!("{before}a little bit{after}")];
        let example = example_in(&answers, "a little bit").unwrap();
        assert_eq!(example.said_phrase, "a little bit");
        assert!(example.sentence().chars().count() <= MAX_EXAMPLE_CHARS);
        assert!(example.before.starts_with("word "));
        assert!(example.before.ends_with(' '));
        assert!(example.after.starts_with(" tail"));
        assert!(example.after.ends_with("tail"));
    }

    #[test]
    fn a_curly_apostrophe_phrase_is_found_in_the_original_text() {
        let answers = vec!["I don\u{2019}t know what to say.".to_string()];
        let example = example_in(&answers, "i don't know").unwrap();
        assert_eq!(example.said_phrase, "I don\u{2019}t know");
        assert_eq!(example.after, " what to say");
    }
}
