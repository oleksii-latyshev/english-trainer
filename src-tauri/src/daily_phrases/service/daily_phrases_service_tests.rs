use super::DailyPhrasesService;
use crate::daily_phrases::domain::bank::bank_material;
use crate::daily_phrases::domain::build_prompt::BuildPrompt;
use crate::daily_phrases::domain::candidate::Candidate;
use crate::daily_phrases::domain::earlier::{EarlierEntry, EarlierPick};
use crate::daily_phrases::domain::material::PhraseSource;
use crate::daily_phrases::domain::progress::{NextPhraseStep, PhraseEntry, PhraseStage};
use crate::daily_phrases::error::DailyPhrasesError;
use crate::daily_phrases::ports::{BuildTranslator, PhraseBook, PhraseSources, PhraseStore};
use crate::learning::ReviewResponse;
use crate::mistakes::domain::practice::InputKind;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct MemoryStore {
    days: Mutex<Vec<(String, PhraseEntry)>>,
    day: Mutex<String>,
    due: Mutex<Vec<EarlierPick>>,
    earlier: Mutex<Vec<(String, EarlierEntry)>>,
}

impl MemoryStore {
    fn set_day(&self, day: &str) {
        *self.day.lock().unwrap() = day.to_string();
    }
}

impl PhraseStore for MemoryStore {
    fn today(&self) -> Result<String, DailyPhrasesError> {
        Ok(self.day.lock().unwrap().clone())
    }

    fn entries(&self, day: &str) -> Result<Vec<PhraseEntry>, DailyPhrasesError> {
        Ok(self
            .days
            .lock()
            .unwrap()
            .iter()
            .filter(|(entry_day, _)| entry_day == day)
            .map(|(_, entry)| entry.clone())
            .collect())
    }

    fn taught_before(&self, day: &str) -> Result<HashSet<String>, DailyPhrasesError> {
        Ok(self
            .days
            .lock()
            .unwrap()
            .iter()
            .filter(|(entry_day, _)| entry_day.as_str() < day)
            .map(|(_, entry)| crate::learning::normalize_phrase(&entry.material.phrase))
            .collect())
    }

    fn create(
        &self,
        day: &str,
        entries: &[PhraseEntry],
        _now_ms: i64,
    ) -> Result<Vec<PhraseEntry>, DailyPhrasesError> {
        self.days
            .lock()
            .unwrap()
            .extend(entries.iter().map(|entry| (day.to_string(), entry.clone())));
        self.entries(day)
    }

    fn save_build_prompt(
        &self,
        day: &str,
        position: u32,
        prompt: &BuildPrompt,
    ) -> Result<(), DailyPhrasesError> {
        for (entry_day, stored) in self.days.lock().unwrap().iter_mut() {
            if entry_day == day && stored.position == position {
                stored.build_prompt = prompt.clone();
            }
        }
        Ok(())
    }

    fn save_progress(
        &self,
        day: &str,
        entry: &PhraseEntry,
        _now_ms: i64,
    ) -> Result<(), DailyPhrasesError> {
        for (entry_day, stored) in self.days.lock().unwrap().iter_mut() {
            if entry_day == day && stored.position == entry.position {
                *stored = entry.clone();
            }
        }
        Ok(())
    }

    fn due_earlier(
        &self,
        _day: &str,
        _now_ms: i64,
        limit: usize,
    ) -> Result<Vec<EarlierPick>, DailyPhrasesError> {
        Ok(self
            .due
            .lock()
            .unwrap()
            .iter()
            .take(limit)
            .cloned()
            .collect())
    }

    fn earlier(&self, day: &str) -> Result<Vec<EarlierEntry>, DailyPhrasesError> {
        let earlier: Vec<EarlierEntry> = self
            .earlier
            .lock()
            .unwrap()
            .iter()
            .filter(|(entry_day, _)| entry_day == day)
            .map(|(_, entry)| entry.clone())
            .collect();
        Ok(earlier
            .into_iter()
            .map(|mut entry| {
                let source = self.entries(&entry.source_day).unwrap();
                entry.prompt = source[entry.source_position as usize].build_prompt.clone();
                entry
            })
            .collect())
    }

    fn create_earlier(
        &self,
        day: &str,
        picks: &[EarlierPick],
        _now_ms: i64,
    ) -> Result<(), DailyPhrasesError> {
        for (position, pick) in picks.iter().enumerate() {
            let source = self.entries(&pick.source_day)?;
            let item = &source[pick.source_position as usize];
            self.earlier.lock().unwrap().push((
                day.to_string(),
                EarlierEntry {
                    position: position as u32,
                    card_id: pick.card_id,
                    source_day: pick.source_day.clone(),
                    source_position: pick.source_position,
                    material: item.material.clone(),
                    prompt: item.build_prompt.clone(),
                    result: None,
                },
            ));
        }
        Ok(())
    }

    fn save_earlier(
        &self,
        day: &str,
        entry: &EarlierEntry,
        _now_ms: i64,
    ) -> Result<(), DailyPhrasesError> {
        for (entry_day, stored) in self.earlier.lock().unwrap().iter_mut() {
            if entry_day == day && stored.position == entry.position {
                *stored = entry.clone();
            }
        }
        Ok(())
    }
}

struct FixedSources(Vec<Candidate>);

impl PhraseSources for FixedSources {
    fn candidates(&self, _now_ms: i64) -> Result<Vec<Candidate>, DailyPhrasesError> {
        Ok(self.0.clone())
    }
}

#[derive(Default)]
struct RecordingBook(Mutex<Vec<String>>, Mutex<Vec<(u64, ReviewResponse)>>);

impl PhraseBook for RecordingBook {
    fn save(&self, phrase: &str, _meaning: &str, _day: &str) -> Result<u64, DailyPhrasesError> {
        let mut saved = self.0.lock().unwrap();
        saved.push(phrase.to_string());
        Ok(saved.len() as u64)
    }

    fn review(&self, card_id: u64, response: ReviewResponse) -> Result<(), DailyPhrasesError> {
        self.1.lock().unwrap().push((card_id, response));
        Ok(())
    }
}

#[derive(Default)]
struct FakeTranslator {
    language: Mutex<Option<String>>,
    failing: Mutex<Vec<String>>,
    calls: Mutex<Vec<String>>,
}

fn unavailable() -> DailyPhrasesError {
    DailyPhrasesError::Translation(crate::translation::TranslationError::new(
        crate::translation::TranslationErrorCode::Unavailable,
        "Translation is not available.",
    ))
}

impl BuildTranslator for FakeTranslator {
    fn native_language(&self) -> Result<String, DailyPhrasesError> {
        self.language
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(unavailable)
    }

    fn translate(
        &self,
        sentence: &str,
        native_language: &str,
    ) -> Result<String, DailyPhrasesError> {
        self.calls.lock().unwrap().push(sentence.to_string());
        if self
            .failing
            .lock()
            .unwrap()
            .iter()
            .any(|text| text == sentence)
        {
            return Err(unavailable());
        }
        Ok(format!("{native_language}: {sentence}"))
    }
}

type Job = Box<dyn FnOnce() + Send>;

fn candidate(phrase: &str) -> Candidate {
    Candidate {
        source: PhraseSource::Debrief,
        phrase: phrase.into(),
        source_note: None,
        said: None,
        better: Some(format!("We can {phrase} before lunch today.")),
        meaning: "to do it".into(),
        question: Some("What will you do today?".into()),
        session_id: Some(2),
        drill: None,
    }
}

struct Fixture {
    service: DailyPhrasesService,
    store: Arc<MemoryStore>,
    book: Arc<RecordingBook>,
    translator: Arc<FakeTranslator>,
    jobs: Arc<Mutex<Vec<Job>>>,
}

impl Fixture {
    fn run_background(&self) {
        let jobs: Vec<Job> = self.jobs.lock().unwrap().drain(..).collect();
        for job in jobs {
            job();
        }
    }
}

fn fixture(candidates: Vec<Candidate>) -> Fixture {
    let store = Arc::new(MemoryStore::default());
    store.set_day("2026-12-11");
    let book = Arc::new(RecordingBook::default());
    let translator = Arc::new(FakeTranslator::default());
    *translator.language.lock().unwrap() = Some("ru".into());
    let jobs: Arc<Mutex<Vec<Job>>> = Arc::default();
    let queued = jobs.clone();
    let service = DailyPhrasesService::new(
        store.clone(),
        Arc::new(FixedSources(candidates)),
        book.clone(),
        translator.clone(),
        move |job: Job| queued.lock().unwrap().push(job),
        || 1_000,
    );
    Fixture {
        service,
        store,
        book,
        translator,
        jobs,
    }
}

fn prompts(f: &Fixture) -> Vec<BuildPrompt> {
    f.store
        .entries("2026-12-11")
        .unwrap()
        .into_iter()
        .map(|entry| entry.build_prompt)
        .collect()
}

#[test]
fn picking_the_set_translates_every_build_sentence_in_the_background_and_keeps_it() {
    let f = fixture(three());
    let view = f.service.start().unwrap();
    assert!(view
        .entries
        .iter()
        .all(|entry| entry.build_prompt.native_language.is_none()));
    assert!(f.translator.calls.lock().unwrap().is_empty());

    f.run_background();

    let stored = f.store.entries("2026-12-11").unwrap();
    for entry in &stored {
        assert_eq!(
            entry.build_prompt,
            BuildPrompt::native("ru", format!("ru: {}", entry.material.build_sentence))
        );
    }
    let view = f.service.start().unwrap();
    assert_eq!(view.entries[0].build_prompt, stored[0].build_prompt);
}

#[test]
fn opening_the_set_again_never_translates_again() {
    let f = fixture(three());
    f.service.start().unwrap();
    f.run_background();
    let calls = f.translator.calls.lock().unwrap().len();

    f.service.start().unwrap();
    f.service.today().unwrap();

    assert!(f.jobs.lock().unwrap().is_empty());
    assert_eq!(f.translator.calls.lock().unwrap().len(), calls);
}

#[test]
fn without_a_native_language_every_prompt_records_the_english_meaning() {
    let f = fixture(three());
    *f.translator.language.lock().unwrap() = None;
    f.service.start().unwrap();
    f.run_background();

    let stored = f.store.entries("2026-12-11").unwrap();
    for entry in &stored {
        assert_eq!(entry.build_prompt, BuildPrompt::meaning_of(&entry.material));
    }
    assert!(f.translator.calls.lock().unwrap().is_empty());
}

#[test]
fn a_failed_translation_keeps_the_meaning_for_that_phrase_only() {
    let f = fixture(three());
    let view = f.service.start().unwrap();
    let failing = view.entries[1].material.build_sentence.clone();
    f.translator.failing.lock().unwrap().push(failing);
    f.run_background();

    let stored = prompts(&f);
    assert!(stored[0].is_native("ru"));
    assert_eq!(
        stored[1],
        BuildPrompt::meaning_of(&view.entries[1].material)
    );
    assert!(stored[2].is_native("ru"));
    f.service
        .answer(0, PhraseStage::Meet, None, InputKind::Typed)
        .unwrap();
}

fn three() -> Vec<Candidate> {
    vec![
        candidate("sort out"),
        candidate("wrap up"),
        candidate("move on"),
    ]
}

fn step(position: u32, stage: PhraseStage) -> Option<NextPhraseStep> {
    Some(NextPhraseStep { position, stage })
}

#[test]
fn starting_picks_the_set_saves_every_phrase_to_memory_and_keeps_the_card() {
    let f = fixture(three());
    let view = f.service.start().unwrap();
    assert_eq!(view.entries.len(), 3);
    assert_eq!(view.next, step(0, PhraseStage::Meet));
    assert_eq!(
        *f.book.0.lock().unwrap(),
        ["sort out", "wrap up", "move on"]
    );
    let stored = f.store.entries("2026-12-11").unwrap();
    assert_eq!(stored[2].card_id, Some(3));
}

#[test]
fn starting_again_returns_the_same_set_without_picking_or_saving_again() {
    let f = fixture(three());
    f.service.start().unwrap();
    f.service
        .answer(0, PhraseStage::Meet, None, InputKind::Typed)
        .unwrap();
    let again = f.service.start().unwrap();
    assert!(again.entries[0].met);
    assert_eq!(f.book.0.lock().unwrap().len(), 3);
}

#[test]
fn a_phrase_taught_yesterday_is_not_taught_today() {
    let f = fixture(three());
    f.store.set_day("2026-12-10");
    f.service.start().unwrap();
    f.store.set_day("2026-12-11");
    let view = f.service.start().unwrap();
    let phrases: Vec<&str> = view
        .entries
        .iter()
        .map(|entry| entry.material.phrase.as_str())
        .collect();
    assert!(!phrases.contains(&"sort out"));
    assert_eq!(phrases.len(), 3);
}

#[test]
fn only_the_next_step_is_accepted() {
    let f = fixture(three());
    f.service.start().unwrap();
    assert!(matches!(
        f.service
            .answer(1, PhraseStage::Meet, None, InputKind::Typed),
        Err(DailyPhrasesError::NotNextStep)
    ));
    assert!(matches!(
        f.service
            .answer(0, PhraseStage::Build, None, InputKind::Typed),
        Err(DailyPhrasesError::NotNextStep)
    ));
    assert!(matches!(
        f.service
            .answer(9, PhraseStage::Meet, None, InputKind::Typed),
        Err(DailyPhrasesError::PhraseNotFound(9))
    ));
}

#[test]
fn answering_before_starting_is_refused() {
    let f = fixture(three());
    assert!(matches!(
        f.service
            .answer(0, PhraseStage::Meet, None, InputKind::Typed),
        Err(DailyPhrasesError::NotStarted)
    ));
}

#[test]
fn an_empty_answer_is_refused_but_meeting_needs_none() {
    let f = fixture(three());
    f.service.start().unwrap();
    f.service
        .answer(0, PhraseStage::Meet, Some(" "), InputKind::Typed)
        .unwrap();
    f.service
        .answer(1, PhraseStage::Meet, None, InputKind::Typed)
        .unwrap();
    f.service
        .answer(2, PhraseStage::Meet, None, InputKind::Typed)
        .unwrap();
    for wordless in ["  ", "-"] {
        assert!(matches!(
            f.service
                .answer(0, PhraseStage::Build, Some(wordless), InputKind::Spoken),
            Err(DailyPhrasesError::EmptyAnswer)
        ));
    }
}

#[test]
fn repeating_a_finished_step_changes_nothing() {
    let f = fixture(three());
    f.service.start().unwrap();
    f.service
        .answer(0, PhraseStage::Meet, None, InputKind::Typed)
        .unwrap();
    let before = f.store.entries("2026-12-11").unwrap();
    let view = f
        .service
        .answer(0, PhraseStage::Meet, None, InputKind::Typed)
        .unwrap();
    assert_eq!(f.store.entries("2026-12-11").unwrap(), before);
    assert_eq!(view.next, step(1, PhraseStage::Meet));
}

#[test]
fn a_whole_session_goes_meet_build_fill_use_phrase_by_phrase_in_each_stage() {
    let f = fixture(vec![candidate("sort out"), candidate("wrap up")]);
    let first = f.service.start().unwrap();
    let sentence = |position: usize| first.entries[position].material.build_sentence.clone();
    let gap = |position: usize| first.entries[position].material.gap.answer.clone();
    let mut order = Vec::new();
    loop {
        let view = f.service.start().unwrap();
        let Some(next) = view.next else { break };
        order.push((next.position, next.stage));
        let position = next.position as usize;
        let answer = match next.stage {
            PhraseStage::Meet => None,
            PhraseStage::Build => Some(sentence(position)),
            PhraseStage::Fill => Some(gap(position)),
            PhraseStage::Use => Some(format!(
                "We {} it.",
                first.entries[position].material.phrase
            )),
        };
        f.service
            .answer(
                next.position,
                next.stage,
                answer.as_deref(),
                InputKind::Typed,
            )
            .unwrap();
    }
    assert_eq!(order.len(), 3 * 4);
    assert_eq!(order[0], (0, PhraseStage::Meet));
    assert_eq!(order[3], (0, PhraseStage::Build));
    let today = f.service.today().unwrap();
    assert!(today.iter().all(|phrase| phrase.used));
    assert_eq!(today[0].use_answer.as_deref(), Some("We sort out it."));
}

#[test]
fn a_use_miss_keeps_the_step_until_the_second_try() {
    let f = fixture(three());
    f.service.start().unwrap();
    for position in 0..3 {
        f.service
            .answer(position, PhraseStage::Meet, None, InputKind::Typed)
            .unwrap();
    }
    for position in 0..3 {
        f.service
            .answer(position, PhraseStage::Build, None, InputKind::Typed)
            .unwrap();
    }
    for position in 0..3 {
        f.service
            .answer(position, PhraseStage::Fill, None, InputKind::Typed)
            .unwrap();
    }
    let view = f
        .service
        .answer(0, PhraseStage::Use, Some("No idea."), InputKind::Spoken)
        .unwrap();
    assert_eq!(view.next, step(0, PhraseStage::Use));
    let view = f
        .service
        .answer(
            0,
            PhraseStage::Use,
            Some("Still no idea."),
            InputKind::Spoken,
        )
        .unwrap();
    assert_eq!(view.next, step(1, PhraseStage::Use));
    assert!(!f.service.today().unwrap()[0].used);
}

#[test]
fn nothing_left_to_teach_is_a_valid_empty_set() {
    let f = fixture(Vec::new());
    for index in 0.. {
        let Some(material) = bank_material(index) else {
            break;
        };
        f.store.days.lock().unwrap().push((
            "2026-12-01".to_string(),
            PhraseEntry::new(0, material, None),
        ));
    }
    let view = f.service.start().unwrap();
    assert!(view.entries.is_empty());
    assert_eq!(view.next, None);
    assert!(f.service.today().unwrap().is_empty());
    assert!(f.book.0.lock().unwrap().is_empty());
}

#[test]
fn today_s_phrases_say_which_sentence_used_them() {
    let f = fixture(three());
    f.service.start().unwrap();
    let uses = f
        .service
        .used_in(&["I am tired. We wrap up at five.".to_string()])
        .unwrap();
    let used: Vec<_> = uses
        .iter()
        .map(|item| (item.phrase.as_str(), item.sentence.as_deref()))
        .collect();
    assert!(used.contains(&("wrap up", Some("We wrap up at five."))));
    assert!(used.contains(&("sort out", None)));
}

#[test]
fn before_the_phrases_start_nothing_is_used() {
    let f = fixture(three());
    assert!(f
        .service
        .used_in(&["We sort out bugs.".to_string()])
        .unwrap()
        .is_empty());
}

fn with_yesterday_due(f: &Fixture) {
    f.store.set_day("2026-12-10");
    f.service.start().unwrap();
    f.run_background();
    f.store.set_day("2026-12-11");
    *f.store.due.lock().unwrap() = (0..3)
        .map(|position| EarlierPick {
            card_id: u64::from(position) + 1,
            source_day: "2026-12-10".into(),
            source_position: position,
        })
        .collect();
}

#[test]
fn due_phrases_of_earlier_days_come_back_before_today_s_set_with_their_native_sentence() {
    let f = fixture(six());
    with_yesterday_due(&f);
    let view = f.service.start().unwrap();
    assert_eq!(view.earlier.len(), 3);
    assert_eq!(view.earlier[0].phrase, "sort out");
    assert!(view.earlier[0].prompt.is_native("ru"));
    assert_eq!(view.earlier[0].result, None);
    assert_eq!(view.entries.len(), 3);
}

#[test]
fn a_spoken_answer_with_the_phrase_is_a_memory_review_and_typed_ones_leave_it_due() {
    let f = fixture(six());
    with_yesterday_due(&f);
    f.service.start().unwrap();
    let view = f
        .service
        .answer_earlier(0, Some("We sort out the bug today."), InputKind::Spoken)
        .unwrap();
    let result = view.earlier[0].result.clone().unwrap();
    assert!(result.used && result.counted);
    f.service
        .answer_earlier(1, Some("We wrap up now."), InputKind::Typed)
        .unwrap();
    f.service
        .answer_earlier(2, Some("Nothing."), InputKind::Spoken)
        .unwrap();
    assert_eq!(
        *f.book.1.lock().unwrap(),
        [
            (1, ReviewResponse::Remembered),
            (3, ReviewResponse::NeedPractice)
        ]
    );
}

#[test]
fn answering_an_earlier_phrase_twice_reviews_it_once() {
    let f = fixture(six());
    with_yesterday_due(&f);
    f.service.start().unwrap();
    for _ in 0..2 {
        f.service
            .answer_earlier(0, Some("sort out"), InputKind::Spoken)
            .unwrap();
    }
    assert_eq!(f.book.1.lock().unwrap().len(), 1);
}

#[test]
fn show_me_shows_the_sentence_without_a_review() {
    let f = fixture(six());
    with_yesterday_due(&f);
    f.service.start().unwrap();
    let view = f.service.answer_earlier(0, None, InputKind::Typed).unwrap();
    assert_eq!(view.earlier[0].result.as_ref().unwrap().answer, None);
    assert!(f.book.1.lock().unwrap().is_empty());
}

#[test]
fn nothing_due_means_no_earlier_part() {
    let f = fixture(three());
    let view = f.service.start().unwrap();
    assert!(view.earlier.is_empty());
}

#[test]
fn earlier_phrases_are_picked_once_and_not_after_the_new_phrases_began() {
    let f = fixture(six());
    with_yesterday_due(&f);
    let due = f.store.due.lock().unwrap().clone();
    f.store.due.lock().unwrap().clear();
    f.service.start().unwrap();
    f.service
        .answer(0, PhraseStage::Meet, None, InputKind::Typed)
        .unwrap();
    *f.store.due.lock().unwrap() = due;
    assert!(f.service.start().unwrap().earlier.is_empty());
}

fn six() -> Vec<Candidate> {
    vec![
        candidate("sort out"),
        candidate("wrap up"),
        candidate("move on"),
        candidate("figure out"),
        candidate("follow up"),
        candidate("set up"),
    ]
}
