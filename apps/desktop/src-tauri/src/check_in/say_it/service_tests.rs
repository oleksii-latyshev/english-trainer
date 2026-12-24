use super::domain::{
    prompt::{CachedPrompt, NewPrompt},
    targets::{Candidates, Source, Target, TargetKey, TargetKind},
};
use super::error::SayItError;
use super::ports::{LearnerContext, PhraseReviewer, PromptStore, SentenceWriter, TargetSource};
use super::service::{SayItPorts, SayItService};
use crate::learning::ReviewResponse;
use crate::mistakes::domain::practice::InputKind;
use crate::personal_profile::PersonalProfile;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

const NOW: i64 = 100_000_000_000;

fn now() -> i64 {
    NOW
}

struct Context {
    language: Mutex<String>,
}

impl LearnerContext for Context {
    fn today(&self) -> Result<String, SayItError> {
        Ok("2026-12-18".into())
    }
    fn native_language(&self) -> Result<String, SayItError> {
        Ok(self.language.lock().unwrap().clone())
    }
    fn profile(&self) -> PersonalProfile {
        PersonalProfile::default()
    }
}

struct Targets(Candidates);

impl TargetSource for Targets {
    fn candidates(&self, _today: &str) -> Result<Candidates, SayItError> {
        Ok(self.0.clone())
    }
}

type Row = (CachedPrompt, Option<(bool, InputKind)>);

#[derive(Default)]
struct Store {
    rows: Mutex<Vec<Row>>,
}

impl Store {
    fn waiting(&self) -> usize {
        self.rows
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, answer)| answer.is_none())
            .count()
    }
    fn answer_of(&self, id: u64) -> Option<(bool, InputKind)> {
        self.rows
            .lock()
            .unwrap()
            .iter()
            .find(|(prompt, _)| prompt.id == id)
            .and_then(|(_, answer)| *answer)
    }
}

fn cached(id: u64, prompt: &NewPrompt) -> CachedPrompt {
    CachedPrompt {
        id,
        key: prompt.key.clone(),
        kind: prompt.kind,
        source: prompt.source,
        target: prompt.target.clone(),
        cue: prompt.cue.clone(),
        native_language: prompt.native_language.clone(),
        english: prompt.english.clone(),
        used_wording: prompt.used_wording.clone(),
        created_at: prompt.created_at,
    }
}

impl PromptStore for Store {
    fn unanswered(&self) -> Result<Vec<CachedPrompt>, SayItError> {
        Ok(self
            .rows
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, answer)| answer.is_none())
            .map(|(prompt, _)| prompt.clone())
            .collect())
    }
    fn find_unanswered(&self, id: u64) -> Result<Option<CachedPrompt>, SayItError> {
        Ok(self
            .unanswered()?
            .into_iter()
            .find(|prompt| prompt.id == id))
    }
    fn made_on(&self, _day: &str) -> Result<Vec<TargetKey>, SayItError> {
        Ok(self
            .rows
            .lock()
            .unwrap()
            .iter()
            .map(|(prompt, _)| prompt.key.clone())
            .collect())
    }
    fn add(&self, prompts: &[NewPrompt]) -> Result<(), SayItError> {
        let mut rows = self.rows.lock().unwrap();
        for prompt in prompts {
            let id = rows.len() as u64 + 1;
            rows.push((cached(id, prompt), None));
        }
        Ok(())
    }
    fn remove(&self, ids: &[u64]) -> Result<(), SayItError> {
        self.rows
            .lock()
            .unwrap()
            .retain(|(prompt, _)| !ids.contains(&prompt.id));
        Ok(())
    }
    fn mark_answered(
        &self,
        id: u64,
        passed: bool,
        input: InputKind,
        _now_ms: i64,
    ) -> Result<(), SayItError> {
        for (prompt, answer) in self.rows.lock().unwrap().iter_mut() {
            if prompt.id == id {
                *answer = Some((passed, input));
            }
        }
        Ok(())
    }
}

#[derive(Default)]
struct Writer {
    generated: Mutex<usize>,
    checked: Mutex<usize>,
    check_reply: Mutex<Option<Value>>,
    during_generation: Mutex<Option<SayItService>>,
}

impl SentenceWriter for Writer {
    fn generate(&self, prompt: &str) -> Result<Value, SayItError> {
        *self.generated.lock().unwrap() += 1;
        if let Some(service) = self.during_generation.lock().unwrap().as_ref() {
            service.refill_in_background();
        }
        let count = prompt.matches("\"kind\":").count();
        let items: Vec<Value> = (0..count)
            .map(|index| {
                json!({
                    "target": index,
                    "cue": "Я устал, однако работаю.",
                    "english": "I am tired; however, I work.",
                    "used": "however",
                })
            })
            .collect();
        Ok(json!({ "items": items }))
    }

    fn check(&self, _prompt: &str) -> Result<Value, SayItError> {
        *self.checked.lock().unwrap() += 1;
        self.check_reply
            .lock()
            .unwrap()
            .clone()
            .ok_or(SayItError::CheckFailed)
    }
}

#[derive(Default)]
struct Reviewer {
    reviews: Mutex<Vec<(u64, ReviewResponse)>>,
}

impl PhraseReviewer for Reviewer {
    fn review(&self, card_id: u64, response: ReviewResponse) -> Result<(), SayItError> {
        self.reviews.lock().unwrap().push((card_id, response));
        Ok(())
    }
}

fn phrase(id: u64, text: &str, source: Source) -> Target {
    Target {
        key: TargetKey::Phrase(id),
        kind: TargetKind::Phrase,
        source,
        text: text.into(),
        note: String::new(),
    }
}

struct Harness {
    service: SayItService,
    store: Arc<Store>,
    writer: Arc<Writer>,
    reviewer: Arc<Reviewer>,
    context: Arc<Context>,
}

fn harness(candidates: Candidates) -> Harness {
    let context = Arc::new(Context {
        language: Mutex::new("ru".into()),
    });
    let store = Arc::new(Store::default());
    let writer = Arc::new(Writer::default());
    let reviewer = Arc::new(Reviewer::default());
    let service = SayItService::new(
        SayItPorts {
            context: context.clone(),
            targets: Arc::new(Targets(candidates)),
            store: store.clone(),
            writer: writer.clone(),
            reviewer: reviewer.clone(),
        },
        |job| job(),
        now,
    );
    Harness {
        service,
        store,
        writer,
        reviewer,
        context,
    }
}

fn five_due() -> Candidates {
    Candidates {
        due: (1..=5)
            .map(|id| phrase(id, "however", Source::Due))
            .collect(),
        ..Candidates::default()
    }
}

fn passing() -> Value {
    json!({"used": true, "keeps_meaning": true, "grammatical": true,
           "natural": "I'm tired today, however I keep working.", "why": ""})
}

#[test]
fn an_empty_cache_is_filled_in_one_call_and_the_prompt_hides_the_english() {
    let harness = harness(five_due());
    let prompt = harness.service.next(None).unwrap().unwrap();
    assert_eq!(prompt.cue, "Я устал, однако работаю.");
    assert_eq!(prompt.target, "however");
    assert_eq!(*harness.writer.generated.lock().unwrap(), 1);
    assert_eq!(harness.store.waiting(), 3);
}

fn mixed() -> Candidates {
    Candidates {
        due: vec![
            phrase(1, "however", Source::Due),
            phrase(2, "by the way", Source::Due),
        ],
        today: vec![phrase(3, "on the fence", Source::Today)],
        rules: vec![],
    }
}

#[test]
fn a_waiting_prompt_for_the_asked_phrase_is_served_without_writing() {
    let harness = harness(mixed());
    harness.service.next(None).unwrap();
    let generated = *harness.writer.generated.lock().unwrap();
    let prompt = harness
        .service
        .next(Some("  On The Fence "))
        .unwrap()
        .unwrap();
    assert_eq!(prompt.target, "on the fence");
    assert_eq!(*harness.writer.generated.lock().unwrap(), generated);
}

#[test]
fn a_phrase_without_a_waiting_prompt_gets_one_written_for_it() {
    let harness = harness(mixed());
    let prompt = harness.service.next(Some("by the way")).unwrap().unwrap();
    assert_eq!(prompt.target, "by the way");
    assert!(harness
        .store
        .unanswered()
        .unwrap()
        .iter()
        .any(|waiting| waiting.target == "by the way"));
}

#[test]
fn an_unknown_phrase_falls_back_to_the_normal_prompt() {
    let harness = harness(mixed());
    let prompt = harness
        .service
        .next(Some("no such phrase"))
        .unwrap()
        .unwrap();
    assert_eq!(prompt.target, "however");
}

#[test]
fn a_warm_cache_answers_without_waiting_for_the_writer_and_the_refill_tops_it_up() {
    let harness = harness(five_due());
    harness.service.next(None).unwrap();
    let before = *harness.writer.generated.lock().unwrap();
    harness.service.next(None).unwrap();
    assert_eq!(*harness.writer.generated.lock().unwrap(), before);
    harness
        .writer
        .check_reply
        .lock()
        .unwrap()
        .replace(passing());
    let first = harness.service.next(None).unwrap().unwrap();
    harness
        .service
        .answer(first.id, "I am tired; however, I work.", InputKind::Spoken)
        .unwrap();
    assert_eq!(*harness.writer.generated.lock().unwrap(), before + 1);
    assert_eq!(harness.store.waiting(), 3);
}

#[test]
fn a_refill_that_starts_while_another_runs_does_nothing() {
    let harness = harness(five_due());
    *harness.writer.during_generation.lock().unwrap() = Some(harness.service.clone());
    harness.service.next(None).unwrap();
    assert_eq!(*harness.writer.generated.lock().unwrap(), 1);
}

#[test]
fn prompts_from_another_language_or_day_are_replaced() {
    let harness = harness(five_due());
    harness.service.next(None).unwrap();
    *harness.context.language.lock().unwrap() = "uk".into();
    let before = *harness.writer.generated.lock().unwrap();
    harness.service.next(None).unwrap().unwrap();
    assert_eq!(*harness.writer.generated.lock().unwrap(), before + 1);
    assert!(harness
        .store
        .unanswered()
        .unwrap()
        .iter()
        .all(|prompt| prompt.native_language == "uk"));
}

#[test]
fn no_native_language_or_english_means_no_prompt_and_no_generation() {
    for language in ["", "en"] {
        let harness = harness(five_due());
        *harness.context.language.lock().unwrap() = language.into();
        assert!(harness.service.next(None).unwrap().is_none());
        assert_eq!(*harness.writer.generated.lock().unwrap(), 0);
    }
}

#[test]
fn no_targets_means_no_prompt() {
    let harness = harness(Candidates::default());
    assert!(harness.service.next(None).unwrap().is_none());
    assert_eq!(*harness.writer.generated.lock().unwrap(), 0);
}

fn ask_and_answer(
    harness: &Harness,
    answer: &str,
    input: InputKind,
) -> Result<super::domain::check::SayItCheck, SayItError> {
    let prompt = harness.service.next(None).unwrap().unwrap();
    harness.service.answer(prompt.id, answer, input)
}

#[test]
fn a_spoken_pass_moves_the_review_forward() {
    let harness = harness(five_due());
    harness
        .writer
        .check_reply
        .lock()
        .unwrap()
        .replace(passing());
    let check = ask_and_answer(&harness, "I am tired; however, I work", InputKind::Spoken).unwrap();
    assert!(check.passed && check.counted);
    assert_eq!(check.why, None);
    assert_eq!(check.answer, "I am tired; however, I work");
    assert_eq!(
        *harness.reviewer.reviews.lock().unwrap(),
        vec![(1, ReviewResponse::Remembered)]
    );
    assert_eq!(harness.store.answer_of(1), Some((true, InputKind::Spoken)));
}

#[test]
fn a_typed_answer_is_checked_and_recorded_without_a_review() {
    let harness = harness(five_due());
    harness
        .writer
        .check_reply
        .lock()
        .unwrap()
        .replace(passing());
    let check = ask_and_answer(&harness, "However, I work.", InputKind::Typed).unwrap();
    assert!(check.passed && !check.counted);
    assert!(harness.reviewer.reviews.lock().unwrap().is_empty());
    assert_eq!(harness.store.answer_of(1), Some((true, InputKind::Typed)));
}

#[test]
fn a_local_miss_skips_the_checker_and_a_spoken_miss_needs_practice() {
    let harness = harness(five_due());
    let check = ask_and_answer(&harness, "I am tired but I work", InputKind::Spoken).unwrap();
    assert!(!check.passed && check.counted);
    assert_eq!(check.natural, "I am tired; however, I work.");
    assert!(check.why.unwrap().contains("however"));
    assert_eq!(*harness.writer.checked.lock().unwrap(), 0);
    assert_eq!(
        *harness.reviewer.reviews.lock().unwrap(),
        vec![(1, ReviewResponse::NeedPractice)]
    );
}

#[test]
fn a_failed_check_leaves_the_prompt_waiting_for_another_try() {
    let harness = harness(five_due());
    let prompt = harness.service.next(None).unwrap().unwrap();
    let error = harness
        .service
        .answer(prompt.id, "I am tired; however, I work", InputKind::Spoken)
        .unwrap_err();
    assert!(matches!(error, SayItError::CheckFailed));
    assert!(harness.store.find_unanswered(prompt.id).unwrap().is_some());
    assert!(harness.reviewer.reviews.lock().unwrap().is_empty());
}

#[test]
fn an_empty_answer_and_an_answered_prompt_are_refused() {
    let harness = harness(five_due());
    harness
        .writer
        .check_reply
        .lock()
        .unwrap()
        .replace(passing());
    let prompt = harness.service.next(None).unwrap().unwrap();
    assert!(matches!(
        harness.service.answer(prompt.id, " ... ", InputKind::Typed),
        Err(SayItError::EmptyAnswer)
    ));
    harness
        .service
        .answer(prompt.id, "However, I work.", InputKind::Typed)
        .unwrap();
    assert!(matches!(
        harness
            .service
            .answer(prompt.id, "However, I work.", InputKind::Typed),
        Err(SayItError::UnknownPrompt)
    ));
}

#[test]
fn a_rule_prompt_is_always_checked_and_never_moves_a_phrase_review() {
    let harness = harness(Candidates {
        rules: vec![Target {
            key: TargetKey::Rule("articles".into()),
            kind: TargetKind::Rule,
            source: Source::Rule,
            text: "Articles".into(),
            note: "a, an, the".into(),
        }],
        ..Candidates::default()
    });
    harness
        .writer
        .check_reply
        .lock()
        .unwrap()
        .replace(passing());
    let check = ask_and_answer(&harness, "Completely different words", InputKind::Spoken).unwrap();
    assert!(check.passed && !check.counted);
    assert_eq!(*harness.writer.checked.lock().unwrap(), 1);
    assert!(harness.reviewer.reviews.lock().unwrap().is_empty());
}
