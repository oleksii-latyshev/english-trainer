use super::lock_in::{item_of, LockInCandidate, LockInItem};
use super::practice::{rule_position, InputKind};
use super::rules::RuleKey;
use super::self_fix::{is_self_fixed, prompt_of, result_of, SelfFixPrompt, SelfFixResult};
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::HashSet;
use ts_rs::TS;

pub const MAX_FIX_ITEMS: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum FixSource {
    Due,
    Repeated,
    LastLesson,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixCandidate {
    pub candidate: LockInCandidate,
    pub next_review_at: i64,
    pub is_due: bool,
    pub rule_conversations: u32,
    pub from_last_lesson: bool,
}

impl FixCandidate {
    fn source(&self) -> Option<FixSource> {
        let repeated = self
            .candidate
            .rule_key
            .is_some_and(RuleKey::counts_as_back_again)
            && self.rule_conversations > 1;
        if self.is_due {
            Some(FixSource::Due)
        } else if repeated {
            Some(FixSource::Repeated)
        } else if self.from_last_lesson {
            Some(FixSource::LastLesson)
        } else {
            None
        }
    }

    fn is_fixable(&self) -> bool {
        !self.candidate.said.trim().is_empty() && !self.candidate.corrected.trim().is_empty()
    }
}

pub fn select_fix_items(candidates: Vec<FixCandidate>) -> Vec<LockInItem> {
    let mut ranked: Vec<(FixSource, FixCandidate)> = candidates
        .into_iter()
        .filter(FixCandidate::is_fixable)
        .filter_map(|candidate| candidate.source().map(|source| (source, candidate)))
        .collect();
    ranked.sort_by_key(|(source, candidate)| {
        (
            *source,
            Reverse(candidate.rule_conversations),
            candidate.next_review_at,
            rule_position(candidate.candidate.rule_key),
            candidate.candidate.sequence,
            candidate.candidate.mistake_id,
        )
    });
    let mut rules: HashSet<RuleKey> = HashSet::new();
    let mut chosen = Vec::new();
    for (source, candidate) in ranked {
        let rule = candidate.candidate.rule_key;
        let rule_taken = rule.is_some_and(|rule| rules.contains(&rule));
        if source == FixSource::Repeated && rule_taken {
            continue;
        }
        rules.extend(rule);
        chosen.push(item_of(candidate.candidate));
        if chosen.len() == MAX_FIX_ITEMS {
            break;
        }
    }
    chosen
}

pub fn calque_items(candidates: Vec<FixCandidate>) -> Vec<LockInItem> {
    candidates
        .into_iter()
        .filter(FixCandidate::is_fixable)
        .map(|candidate| item_of(candidate.candidate))
        .filter(|item| item.calque.is_some())
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixAttempt {
    pub input: Option<InputKind>,
    pub answer: String,
    pub passed: bool,
    pub new_step: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SaidAloud {
    pub heard: Option<String>,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixEntry {
    pub position: u32,
    pub item: LockInItem,
    pub fix: Option<FixAttempt>,
    pub said: Option<SaidAloud>,
}

pub fn fix_passes(item: &LockInItem, answer: Option<&str>, input: InputKind) -> bool {
    answer.is_some_and(|text| is_self_fixed(item, text.trim(), input))
}

pub fn said_aloud(item: &LockInItem, transcript: Option<&str>) -> SaidAloud {
    let heard = transcript
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string);
    SaidAloud {
        passed: heard
            .as_deref()
            .is_some_and(|text| is_self_fixed(item, text, InputKind::Spoken)),
        heard,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct FixYesterdayCard {
    pub position: u32,
    pub prompt: SelfFixPrompt,
    pub result: Option<SelfFixResult>,
    pub said: Option<SaidAloud>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct FixYesterdayView {
    pub cards: Vec<FixYesterdayCard>,
}

pub fn view_of(entries: &[FixEntry]) -> FixYesterdayView {
    FixYesterdayView {
        cards: entries
            .iter()
            .map(|entry| FixYesterdayCard {
                position: entry.position,
                prompt: prompt_of(&entry.item),
                result: entry.fix.as_ref().map(|fix| {
                    result_of(
                        &entry.item,
                        &fix.answer,
                        fix.input,
                        fix.passed,
                        fix.new_step,
                    )
                }),
                said: entry.said.clone(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(id: u64, rule: Option<RuleKey>) -> FixCandidate {
        FixCandidate {
            candidate: LockInCandidate {
                mistake_id: id,
                rule_key: rule,
                sequence: 1,
                question: "What did you do?".into(),
                said: "I have went home.".into(),
                corrected: "I went home.".into(),
                answer: "Yesterday I have went home.".into(),
                review_explanation: "Use the past simple for a finished time.".into(),
                lesson: None,
                contrast: Vec::new(),
                calque: None,
                is_target_phrase: false,
            },
            next_review_at: 0,
            is_due: false,
            rule_conversations: 1,
            from_last_lesson: false,
        }
    }

    fn due(id: u64, next_review_at: i64) -> FixCandidate {
        FixCandidate {
            is_due: true,
            next_review_at,
            ..candidate(id, Some(RuleKey::Articles))
        }
    }

    fn ids(items: &[LockInItem]) -> Vec<u64> {
        items.iter().map(|item| item.mistake_id).collect()
    }

    #[test]
    fn due_mistakes_come_first_then_repeated_rules_then_the_last_lesson() {
        let repeated = FixCandidate {
            rule_conversations: 3,
            ..candidate(2, Some(RuleKey::Prepositions))
        };
        let last_lesson = FixCandidate {
            from_last_lesson: true,
            ..candidate(3, None)
        };
        let items = select_fix_items(vec![last_lesson, repeated, due(1, 50)]);
        assert_eq!(ids(&items), [1, 2, 3]);
    }

    #[test]
    fn the_oldest_due_mistake_leads() {
        let items = select_fix_items(vec![due(1, 90), due(2, 10)]);
        assert_eq!(ids(&items), [2, 1]);
    }

    #[test]
    fn a_repeated_rule_brings_one_mistake_and_never_doubles_a_rule_already_chosen() {
        let first = FixCandidate {
            rule_conversations: 2,
            ..candidate(2, Some(RuleKey::Prepositions))
        };
        let second = FixCandidate {
            rule_conversations: 2,
            ..candidate(3, Some(RuleKey::Prepositions))
        };
        let same_as_due = FixCandidate {
            rule_conversations: 4,
            ..candidate(4, Some(RuleKey::Articles))
        };
        let items = select_fix_items(vec![due(1, 0), first, second, same_as_due]);
        assert_eq!(ids(&items), [1, 2]);
    }

    #[test]
    fn a_rule_seen_in_one_conversation_or_an_other_rule_is_not_repeated() {
        let once = candidate(1, Some(RuleKey::Prepositions));
        let other = FixCandidate {
            rule_conversations: 5,
            ..candidate(2, Some(RuleKey::Other))
        };
        assert!(select_fix_items(vec![once, other]).is_empty());
    }

    #[test]
    fn at_most_six_items_and_none_without_a_correction() {
        let mut candidates: Vec<FixCandidate> = (1..=8).map(|id| due(id, 0)).collect();
        candidates[0].candidate.corrected = " ".into();
        let items = select_fix_items(candidates);
        assert_eq!(ids(&items), [2, 3, 4, 5, 6, 7]);
    }

    #[test]
    fn a_fix_passes_on_the_corrected_sentence_and_show_me_never_passes() {
        let item = item_of(candidate(1, None).candidate);
        assert!(fix_passes(&item, Some(" I went home. "), InputKind::Typed));
        assert!(!fix_passes(
            &item,
            Some("I have went home."),
            InputKind::Typed
        ));
        assert!(!fix_passes(&item, None, InputKind::Typed));
    }

    #[test]
    fn saying_it_aloud_is_checked_locally_and_moving_on_is_kept_apart() {
        let item = item_of(candidate(1, None).candidate);
        assert_eq!(
            said_aloud(&item, Some("um I went home")),
            SaidAloud {
                heard: Some("um I went home".into()),
                passed: true
            }
        );
        assert!(!said_aloud(&item, Some("I go home")).passed);
        assert_eq!(
            said_aloud(&item, None),
            SaidAloud {
                heard: None,
                passed: false
            }
        );
    }

    #[test]
    fn the_view_shows_the_prompt_the_result_and_what_was_said() {
        let item = item_of(candidate(1, None).candidate);
        let entries = [FixEntry {
            position: 0,
            item,
            fix: Some(FixAttempt {
                input: Some(InputKind::Typed),
                answer: "I went home.".into(),
                passed: true,
                new_step: Some(2),
            }),
            said: None,
        }];
        let view = view_of(&entries);
        let card = &view.cards[0];
        assert_eq!(card.prompt.question, "What did you do?");
        assert!(card.prompt.said_words.iter().any(|word| word.flagged));
        let result = card.result.as_ref().unwrap();
        assert!(result.passed);
        assert_eq!(result.keep, "I went home.");
        assert_eq!(result.new_step, Some(2));
        assert_eq!(card.said, None);
    }
}
