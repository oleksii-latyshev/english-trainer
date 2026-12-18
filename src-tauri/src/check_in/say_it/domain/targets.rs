use serde::Serialize;
use std::collections::HashSet;
use ts_rs::TS;

pub const BATCH_SIZE: usize = 3;
pub const MAX_PROMPTS_PER_TARGET_PER_DAY: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TargetKey {
    Phrase(u64),
    Rule(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TargetKind {
    Phrase,
    Rule,
}

impl TargetKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Phrase => "phrase",
            Self::Rule => "rule",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "phrase" => Some(Self::Phrase),
            "rule" => Some(Self::Rule),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Due,
    Today,
    Rule,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Due => "due",
            Self::Today => "today",
            Self::Rule => "rule",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "due" => Some(Self::Due),
            "today" => Some(Self::Today),
            "rule" => Some(Self::Rule),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub key: TargetKey,
    pub kind: TargetKind,
    pub source: Source,
    pub text: String,
    pub note: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Candidates {
    pub due: Vec<Target>,
    pub today: Vec<Target>,
    pub rules: Vec<Target>,
}

fn usable(
    list: Vec<Target>,
    skip: &HashSet<TargetKey>,
    served_today: &[TargetKey],
    taken: &mut HashSet<TargetKey>,
) -> std::collections::VecDeque<Target> {
    list.into_iter()
        .filter(|target| {
            let served = served_today
                .iter()
                .filter(|key| **key == target.key)
                .count();
            !skip.contains(&target.key)
                && served < MAX_PROMPTS_PER_TARGET_PER_DAY
                && taken.insert(target.key.clone())
        })
        .collect()
}

pub fn choose_targets(
    candidates: Candidates,
    needed: usize,
    skip: &HashSet<TargetKey>,
    served_today: &[TargetKey],
) -> Vec<Target> {
    let mut taken = HashSet::new();
    let mut lanes = [
        usable(candidates.due, skip, served_today, &mut taken),
        usable(candidates.today, skip, served_today, &mut taken),
        usable(candidates.rules, skip, served_today, &mut taken),
    ];
    let mut chosen = Vec::new();
    while chosen.len() < needed && lanes.iter().any(|lane| !lane.is_empty()) {
        for lane in &mut lanes {
            if chosen.len() == needed {
                break;
            }
            if let Some(target) = lane.pop_front() {
                chosen.push(target);
            }
        }
    }
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phrase(id: u64, source: Source) -> Target {
        Target {
            key: TargetKey::Phrase(id),
            kind: TargetKind::Phrase,
            source,
            text: format!("phrase {id}"),
            note: String::new(),
        }
    }

    fn rule(name: &str) -> Target {
        Target {
            key: TargetKey::Rule(name.into()),
            kind: TargetKind::Rule,
            source: Source::Rule,
            text: name.into(),
            note: String::new(),
        }
    }

    fn keys(targets: &[Target]) -> Vec<TargetKey> {
        targets.iter().map(|target| target.key.clone()).collect()
    }

    #[test]
    fn sources_take_turns_starting_with_due() {
        let candidates = Candidates {
            due: vec![phrase(1, Source::Due), phrase(2, Source::Due)],
            today: vec![phrase(3, Source::Today), phrase(4, Source::Today)],
            rules: vec![rule("articles"), rule("prepositions")],
        };
        let chosen = choose_targets(candidates, 5, &HashSet::new(), &[]);
        assert_eq!(
            keys(&chosen),
            vec![
                TargetKey::Phrase(1),
                TargetKey::Phrase(3),
                TargetKey::Rule("articles".into()),
                TargetKey::Phrase(2),
                TargetKey::Phrase(4),
            ]
        );
    }

    #[test]
    fn an_empty_source_hands_its_turn_to_the_others() {
        let candidates = Candidates {
            due: vec![],
            today: vec![phrase(3, Source::Today)],
            rules: vec![rule("articles"), rule("prepositions")],
        };
        let chosen = choose_targets(candidates, 3, &HashSet::new(), &[]);
        assert_eq!(chosen.len(), 3);
        assert_eq!(chosen[0].key, TargetKey::Phrase(3));
    }

    #[test]
    fn a_phrase_that_is_due_and_from_today_counts_once_as_due() {
        let candidates = Candidates {
            due: vec![phrase(1, Source::Due)],
            today: vec![phrase(1, Source::Today)],
            rules: vec![],
        };
        let chosen = choose_targets(candidates, 3, &HashSet::new(), &[]);
        assert_eq!(chosen.len(), 1);
        assert_eq!(chosen[0].source, Source::Due);
    }

    #[test]
    fn targets_waiting_in_the_cache_are_skipped() {
        let candidates = Candidates {
            due: vec![phrase(1, Source::Due), phrase(2, Source::Due)],
            ..Candidates::default()
        };
        let skip = HashSet::from([TargetKey::Phrase(1)]);
        let chosen = choose_targets(candidates, 3, &skip, &[]);
        assert_eq!(keys(&chosen), vec![TargetKey::Phrase(2)]);
    }

    #[test]
    fn the_same_target_gets_at_most_two_prompts_a_day() {
        let candidates = Candidates {
            due: vec![phrase(1, Source::Due), phrase(2, Source::Due)],
            ..Candidates::default()
        };
        let served = [TargetKey::Phrase(1), TargetKey::Phrase(1)];
        let chosen = choose_targets(candidates.clone(), 3, &HashSet::new(), &served);
        assert_eq!(keys(&chosen), vec![TargetKey::Phrase(2)]);
        let once = [TargetKey::Phrase(1)];
        let chosen = choose_targets(candidates, 3, &HashSet::new(), &once);
        assert_eq!(chosen.len(), 2);
    }

    #[test]
    fn nothing_is_chosen_without_candidates() {
        assert!(choose_targets(Candidates::default(), 3, &HashSet::new(), &[]).is_empty());
    }
}
