use super::domain::{
    check::{check_prompt, local_miss, parse_check, review_of, SayItCheck, Verdict},
    generation::{generation_prompt, parse_generated},
    prompt::{speaks_a_foreign_language, CachedPrompt, NewPrompt, SayItPrompt},
    targets::{choose_targets, Target, TargetKey, TargetKind, BATCH_SIZE},
};
use super::error::SayItError;
use super::ports::{LearnerContext, PhraseReviewer, PromptStore, SentenceWriter, TargetSource};
use crate::mistakes::domain::answer::has_words;
use crate::mistakes::domain::practice::InputKind;
use crate::mistakes::RuleKey;
use std::collections::HashSet;
use std::sync::{Arc, Mutex, TryLockError};

type Job = Box<dyn FnOnce() + Send>;

pub fn spawn_refill_thread(job: Job) {
    std::thread::spawn(job);
}

pub struct SayItPorts {
    pub context: Arc<dyn LearnerContext>,
    pub targets: Arc<dyn TargetSource>,
    pub store: Arc<dyn PromptStore>,
    pub writer: Arc<dyn SentenceWriter>,
    pub reviewer: Arc<dyn PhraseReviewer>,
}

#[derive(Clone)]
pub struct SayItService {
    ports: Arc<SayItPorts>,
    spawn: Arc<dyn Fn(Job) + Send + Sync>,
    now_ms: fn() -> i64,
    gate: Arc<Mutex<()>>,
}

fn rule_summary(prompt: &CachedPrompt) -> &'static str {
    match &prompt.key {
        TargetKey::Rule(key) => RuleKey::parse(key).map_or("", |rule| rule.info().summary),
        TargetKey::Phrase(_) => "",
    }
}

impl SayItService {
    pub fn new(
        ports: SayItPorts,
        spawn: impl Fn(Job) + Send + Sync + 'static,
        now_ms: fn() -> i64,
    ) -> Self {
        Self {
            ports: Arc::new(ports),
            spawn: Arc::new(spawn),
            now_ms,
            gate: Arc::default(),
        }
    }

    fn language(&self) -> Result<Option<String>, SayItError> {
        let language = self.ports.context.native_language()?;
        Ok(speaks_a_foreign_language(&language).then_some(language))
    }

    fn first_valid(
        &self,
        language: &str,
        phrase: Option<&str>,
    ) -> Result<Option<CachedPrompt>, SayItError> {
        let now = (self.now_ms)();
        Ok(self.ports.store.unanswered()?.into_iter().find(|prompt| {
            prompt.is_valid(now, language)
                && phrase
                    .is_none_or(|wanted| prompt.target.trim().eq_ignore_ascii_case(wanted.trim()))
        }))
    }

    fn write_prompts(&self, language: &str, targets: &[Target]) -> Result<(), SayItError> {
        let now = (self.now_ms)();
        let request = generation_prompt(&self.ports.context.profile(), language, targets);
        let written = parse_generated(self.ports.writer.generate(&request)?, targets);
        let made: Vec<NewPrompt> = written
            .into_iter()
            .map(|item| {
                let target = &targets[item.target_index];
                NewPrompt {
                    key: target.key.clone(),
                    kind: target.kind,
                    source: target.source,
                    target: target.text.clone(),
                    cue: item.cue,
                    native_language: language.to_string(),
                    english: item.english,
                    used_wording: item.used,
                    created_at: now,
                }
            })
            .collect();
        self.ports.store.add(&made)
    }

    fn write_about(&self, language: &str, phrase: &str) -> Result<(), SayItError> {
        let today = self.ports.context.today()?;
        let candidates = self.ports.targets.candidates(&today)?;
        let wanted = candidates
            .due
            .into_iter()
            .chain(candidates.today)
            .find(|target| target.text.trim().eq_ignore_ascii_case(phrase.trim()));
        match wanted {
            Some(target) => self.write_prompts(language, &[target]),
            None => Ok(()),
        }
    }

    fn fill(&self, language: &str) -> Result<(), SayItError> {
        let now = (self.now_ms)();
        let (valid, stale): (Vec<_>, Vec<_>) = self
            .ports
            .store
            .unanswered()?
            .into_iter()
            .partition(|prompt| prompt.is_valid(now, language));
        let stale: Vec<u64> = stale.iter().map(|prompt| prompt.id).collect();
        if !stale.is_empty() {
            self.ports.store.remove(&stale)?;
        }
        let needed = BATCH_SIZE.saturating_sub(valid.len());
        if needed == 0 {
            return Ok(());
        }
        let today = self.ports.context.today()?;
        let waiting: HashSet<TargetKey> = valid.iter().map(|prompt| prompt.key.clone()).collect();
        let targets = choose_targets(
            self.ports.targets.candidates(&today)?,
            needed,
            &waiting,
            &self.ports.store.made_on(&today)?,
        );
        if targets.is_empty() {
            return Ok(());
        }
        self.write_prompts(language, &targets)
    }

    pub fn refill_in_background(&self) {
        let service = self.clone();
        (self.spawn)(Box::new(move || service.refill_if_idle()));
    }

    fn refill_if_idle(&self) {
        let _gate = match self.gate.try_lock() {
            Ok(gate) => gate,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return,
        };
        if let Ok(Some(language)) = self.language() {
            if let Err(error) = self.fill(&language) {
                eprintln!("say-it refill failed: {error}");
            }
        }
    }

    pub fn next(&self, phrase: Option<&str>) -> Result<Option<SayItPrompt>, SayItError> {
        let Some(language) = self.language()? else {
            return Ok(None);
        };
        let mut prompt = self.first_valid(&language, phrase)?;
        if prompt.is_none() {
            let _gate = self
                .gate
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            prompt = self.first_valid(&language, phrase)?;
            if prompt.is_none() {
                if let Some(phrase) = phrase {
                    self.write_about(&language, phrase)?;
                    prompt = self.first_valid(&language, Some(phrase))?;
                }
            }
            if prompt.is_none() {
                prompt = self.first_valid(&language, None)?;
            }
            if prompt.is_none() {
                self.fill(&language)?;
                prompt = self.first_valid(&language, None)?;
            }
        }
        self.refill_in_background();
        Ok(prompt.as_ref().map(SayItPrompt::from))
    }

    fn verdict(&self, prompt: &CachedPrompt, answer: &str) -> Result<Verdict, SayItError> {
        if let Some(miss) = local_miss(prompt, answer) {
            return Ok(miss);
        }
        let request = check_prompt(prompt, rule_summary(prompt), answer);
        parse_check(self.ports.writer.check(&request)?, prompt).ok_or(SayItError::CheckFailed)
    }

    pub fn answer(
        &self,
        prompt_id: u64,
        answer: &str,
        input: InputKind,
    ) -> Result<SayItCheck, SayItError> {
        if !has_words(answer) {
            return Err(SayItError::EmptyAnswer);
        }
        let answer = answer.trim();
        let prompt = self
            .ports
            .store
            .find_unanswered(prompt_id)?
            .ok_or(SayItError::UnknownPrompt)?;
        let verdict = self.verdict(&prompt, answer)?;
        let review = review_of(prompt.kind, input, verdict.passed);
        if let (Some(response), TargetKey::Phrase(card_id)) = (review, &prompt.key) {
            self.ports.reviewer.review(*card_id, response)?;
        }
        self.ports
            .store
            .mark_answered(prompt.id, verdict.passed, input, (self.now_ms)())?;
        self.refill_in_background();
        Ok(SayItCheck {
            passed: verdict.passed,
            answer: answer.to_string(),
            natural: verdict.natural,
            why: verdict.why,
            counted: review.is_some() && prompt.kind == TargetKind::Phrase,
        })
    }
}
