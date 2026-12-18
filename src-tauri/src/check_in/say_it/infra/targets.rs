use crate::check_in::say_it::domain::targets::{Candidates, Source, Target, TargetKey, TargetKind};
use crate::check_in::say_it::error::SayItError;
use crate::check_in::say_it::ports::TargetSource;
use crate::conversation::SessionStore;
use crate::learning::{LearningService, PhraseCardRecord, PhraseOrigin};
use crate::mistakes::RuleKey;

pub struct MemoryAndMistakeTargets {
    learning: LearningService,
    sessions: SessionStore,
}

impl MemoryAndMistakeTargets {
    pub fn new(learning: LearningService, sessions: SessionStore) -> Self {
        Self { learning, sessions }
    }

    fn open_rules(&self) -> Result<Vec<Target>, SayItError> {
        let keys: Vec<String> = self
            .sessions
            .with_connection(|connection| {
                let mut statement = connection.prepare(
                    "SELECT rule_key FROM mistakes
                     WHERE rule_key IS NOT NULL AND fixed_at IS NULL AND status != 'archived'
                     GROUP BY rule_key ORDER BY COUNT(*) DESC, MAX(id) DESC",
                )?;
                let rows = statement.query_map([], |row| row.get(0))?;
                rows.collect::<rusqlite::Result<Vec<String>>>()
            })
            .map_err(SayItError::storage("read the open rules for"))?;
        Ok(keys
            .into_iter()
            .filter_map(|key| {
                let rule = RuleKey::parse(&key)?;
                Some(Target {
                    key: TargetKey::Rule(key),
                    kind: TargetKind::Rule,
                    source: Source::Rule,
                    text: rule.info().title.to_string(),
                    note: rule.info().summary.to_string(),
                })
            })
            .collect())
    }
}

fn phrase_target(card: &PhraseCardRecord, source: Source) -> Target {
    Target {
        key: TargetKey::Phrase(card.id),
        kind: TargetKind::Phrase,
        source,
        text: card.phrase.clone(),
        note: card.meaning_or_note.clone(),
    }
}

fn is_from_today(card: &PhraseCardRecord, today: &str) -> bool {
    card.origins.iter().any(|origin| {
        origin.origin == PhraseOrigin::PhraseOfTheDay && origin.lesson_day.as_deref() == Some(today)
    })
}

impl TargetSource for MemoryAndMistakeTargets {
    fn candidates(&self, today: &str) -> Result<Candidates, SayItError> {
        let cards = self
            .learning
            .memory()
            .map_err(SayItError::Memory)?
            .phrase_cards;
        let mut due: Vec<&PhraseCardRecord> = cards.iter().filter(|card| card.is_due).collect();
        due.sort_by_key(|card| card.next_review_at);
        Ok(Candidates {
            due: due
                .into_iter()
                .map(|card| phrase_target(card, Source::Due))
                .collect(),
            today: cards
                .iter()
                .filter(|card| is_from_today(card, today))
                .map(|card| phrase_target(card, Source::Today))
                .collect(),
            rules: self.open_rules()?,
        })
    }
}
