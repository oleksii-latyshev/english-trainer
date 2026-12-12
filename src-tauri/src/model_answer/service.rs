use super::{
    domain::{
        gaps, question_seed, shadow, validate, AnswerPhrase, GapCheck, ModelAnswerView, ShadowTake,
        StoredAnswer, StoredStatus, WriteFailure,
    },
    error::ModelAnswerError,
    ports::{ModelAnswerStore, ModelAnswerWriter, PhraseSource},
};
use crate::conversation::domain::topics::topic_opening_question;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

type Job = Box<dyn FnOnce() + Send>;
type Spawn = dyn Fn(Job) + Send + Sync;

pub fn spawn_thread(job: Job) {
    std::thread::spawn(job);
}

struct Inner {
    store: Arc<dyn ModelAnswerStore>,
    phrases: Arc<dyn PhraseSource>,
    writer: Arc<dyn ModelAnswerWriter>,
    spawn: Arc<Spawn>,
    in_flight: AtomicBool,
}

#[derive(Clone)]
pub struct ModelAnswerService {
    inner: Arc<Inner>,
}

impl ModelAnswerService {
    pub fn new(
        store: impl ModelAnswerStore + 'static,
        phrases: impl PhraseSource + 'static,
        writer: impl ModelAnswerWriter + 'static,
        spawn: impl Fn(Job) + Send + Sync + 'static,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                store: Arc::new(store),
                phrases: Arc::new(phrases),
                writer: Arc::new(writer),
                spawn: Arc::new(spawn),
                in_flight: AtomicBool::new(false),
            }),
        }
    }

    pub fn prepare(
        &self,
        topic_id: &str,
        topic_custom: Option<&str>,
    ) -> Result<ModelAnswerView, ModelAnswerError> {
        let day = self.inner.store.today()?;
        let existing = self.inner.store.load(&day)?;
        let claimed = !existing
            .as_ref()
            .is_some_and(|answer| answer.status == StoredStatus::Ready)
            && self
                .inner
                .in_flight
                .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                .is_ok();
        if !claimed {
            return self.view(existing.as_ref());
        }
        match self.begin(day, topic_id, topic_custom) {
            Ok(preparing) => self.view(Some(&preparing)),
            Err(error) => {
                self.inner.in_flight.store(false, Ordering::Release);
                Err(error)
            }
        }
    }

    pub fn today(&self) -> Result<ModelAnswerView, ModelAnswerError> {
        let day = self.inner.store.today()?;
        let stored = self.inner.store.load(&day)?;
        self.view(stored.as_ref())
    }

    pub fn check_take(&self, index: u32, transcript: &str) -> Result<ShadowTake, ModelAnswerError> {
        let day = self.inner.store.today()?;
        let mut answer = self
            .inner
            .store
            .load(&day)?
            .filter(|answer| answer.status == StoredStatus::Ready)
            .ok_or(ModelAnswerError::NotReady)?;
        let sentence = usize::try_from(index)
            .ok()
            .and_then(|position| answer.sentences.get(position))
            .ok_or(ModelAnswerError::UnknownSentence)?;
        let take = shadow::check_take(sentence, transcript);
        if answer.shadowed.insert(index) {
            self.inner.store.save(&answer)?;
        }
        Ok(take)
    }

    pub fn check_gap(&self, index: u32, typed: &str) -> Result<GapCheck, ModelAnswerError> {
        let day = self.inner.store.today()?;
        let mut answer = self
            .inner
            .store
            .load(&day)?
            .filter(|answer| answer.status == StoredStatus::Ready)
            .ok_or(ModelAnswerError::NotReady)?;
        let phrases = self.inner.phrases.phrases()?;
        let spot = usize::try_from(index)
            .ok()
            .and_then(|position| {
                gaps::find_gaps(&answer.sentences, &phrases)
                    .into_iter()
                    .nth(position)
            })
            .ok_or(ModelAnswerError::UnknownSentence)?;
        let correct = gaps::is_same_wording(typed, &spot.wordings);
        if correct && answer.caught.insert(index) {
            self.inner.store.save(&answer)?;
        }
        Ok(GapCheck {
            correct,
            answer: spot.answer,
        })
    }

    fn begin(
        &self,
        day: String,
        topic_id: &str,
        topic_custom: Option<&str>,
    ) -> Result<StoredAnswer, ModelAnswerError> {
        let question = topic_opening_question(topic_id, topic_custom, question_seed(&day));
        let phrases = self.inner.phrases.phrases()?;
        let preparing = StoredAnswer::preparing(day, question);
        self.inner.store.save(&preparing)?;
        let inner = Arc::clone(&self.inner);
        let job_answer = preparing.clone();
        (self.inner.spawn)(Box::new(move || inner.finish(job_answer, &phrases)));
        Ok(preparing)
    }

    fn view(&self, stored: Option<&StoredAnswer>) -> Result<ModelAnswerView, ModelAnswerError> {
        let Some(stored) = stored else {
            return Ok(ModelAnswerView::none());
        };
        let phrases = if stored.status == StoredStatus::Ready {
            self.inner.phrases.phrases()?
        } else {
            Vec::new()
        };
        Ok(ModelAnswerView::of(stored, &phrases))
    }
}

impl Inner {
    fn finish(&self, preparing: StoredAnswer, phrases: &[AnswerPhrase]) {
        let outcome = self
            .writer
            .write(&preparing.question, phrases)
            .and_then(|sentences| validate(sentences).ok_or(WriteFailure::Other));
        let settled = match outcome {
            Ok(sentences) => preparing.ready(sentences),
            Err(failure) => preparing.failed(failure),
        };
        if let Err(error) = self.store.save(&settled) {
            crate::diagnostics::log(
                "model_answer",
                format_args!("The model answer was not saved: {error}"),
            );
        }
        self.in_flight.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Clone, Default)]
    struct MemoryStore {
        answer: Arc<Mutex<Option<StoredAnswer>>>,
    }

    impl ModelAnswerStore for MemoryStore {
        fn today(&self) -> Result<String, ModelAnswerError> {
            Ok("2026-12-11".into())
        }

        fn load(&self, day: &str) -> Result<Option<StoredAnswer>, ModelAnswerError> {
            Ok(self
                .answer
                .lock()
                .unwrap()
                .clone()
                .filter(|answer| answer.day == day))
        }

        fn save(&self, answer: &StoredAnswer) -> Result<(), ModelAnswerError> {
            *self.answer.lock().unwrap() = Some(answer.clone());
            Ok(())
        }
    }

    struct FixedPhrases;

    impl PhraseSource for FixedPhrases {
        fn phrases(&self) -> Result<Vec<AnswerPhrase>, ModelAnswerError> {
            Ok(vec![AnswerPhrase {
                phrase: "keep track of".into(),
                forms: vec!["kept track of".into()],
            }])
        }
    }

    type Reply = Result<Vec<String>, WriteFailure>;

    #[derive(Clone)]
    struct ScriptedWriter {
        replies: Arc<Mutex<Vec<Reply>>>,
        calls: Arc<Mutex<u32>>,
    }

    impl ScriptedWriter {
        fn new(replies: Vec<Reply>) -> Self {
            Self {
                replies: Arc::new(Mutex::new(replies)),
                calls: Arc::default(),
            }
        }
    }

    impl ModelAnswerWriter for ScriptedWriter {
        fn write(
            &self,
            _question: &str,
            _phrases: &[AnswerPhrase],
        ) -> Result<Vec<String>, WriteFailure> {
            *self.calls.lock().unwrap() += 1;
            self.replies.lock().unwrap().remove(0)
        }
    }

    fn good() -> Reply {
        Ok(vec![
            "Last week I kept track of every task.".into(),
            "It helped me stay calm.".into(),
            "I would do it again.".into(),
        ])
    }

    fn service(replies: Vec<Reply>) -> (ModelAnswerService, MemoryStore, ScriptedWriter) {
        let store = MemoryStore::default();
        let writer = ScriptedWriter::new(replies);
        let service =
            ModelAnswerService::new(store.clone(), FixedPhrases, writer.clone(), |job: Job| {
                job()
            });
        (service, store, writer)
    }

    fn prepare(service: &ModelAnswerService) -> ModelAnswerView {
        service.prepare("work_technology", None).unwrap()
    }

    #[test]
    fn nothing_is_prepared_until_asked() {
        let (service, _, _) = service(vec![]);
        assert_eq!(service.today().unwrap(), ModelAnswerView::none());
    }

    #[test]
    fn prepare_writes_once_and_a_second_call_changes_nothing() {
        let (service, _, writer) = service(vec![good()]);
        prepare(&service);
        let ready = service.today().unwrap();
        assert_eq!(ready.sentences.len(), 3);
        assert_eq!(ready.phrases_in_it, ["keep track of"]);
        assert!(ready.question.is_some());
        let again = prepare(&service);
        assert_eq!(again, ready);
        assert_eq!(*writer.calls.lock().unwrap(), 1);
    }

    #[test]
    fn a_failure_is_saved_with_its_reason_and_a_later_prepare_retries() {
        let (service, _, writer) = service(vec![Err(WriteFailure::SignedOut), good()]);
        prepare(&service);
        let failed = service.today().unwrap();
        assert_eq!(failed.failure.as_deref(), Some("signed_out"));
        assert!(failed.sentences.is_empty());
        prepare(&service);
        assert_eq!(service.today().unwrap().sentences.len(), 3);
        assert_eq!(*writer.calls.lock().unwrap(), 2);
    }

    #[test]
    fn an_invalid_batch_fails_the_answer() {
        let (service, _, _) = service(vec![Ok(vec!["Only one.".into()])]);
        prepare(&service);
        let view = service.today().unwrap();
        assert_eq!(view.failure.as_deref(), Some("other"));
    }

    #[test]
    fn a_preparing_row_left_by_a_previous_run_is_retried() {
        let (service, store, writer) = service(vec![good()]);
        store
            .save(&StoredAnswer::preparing("2026-12-11".into(), "Old?".into()))
            .unwrap();
        prepare(&service);
        assert_eq!(*writer.calls.lock().unwrap(), 1);
        assert_eq!(service.today().unwrap().sentences.len(), 3);
    }

    #[test]
    fn a_job_already_in_flight_is_not_started_twice() {
        let store = MemoryStore::default();
        let writer = ScriptedWriter::new(vec![good()]);
        let queued: Arc<Mutex<Vec<Job>>> = Arc::default();
        let sink = Arc::clone(&queued);
        let service =
            ModelAnswerService::new(store, FixedPhrases, writer.clone(), move |job: Job| {
                sink.lock().unwrap().push(job)
            });
        assert_eq!(
            prepare(&service).status,
            super::super::domain::ModelAnswerStatus::Preparing
        );
        prepare(&service);
        assert_eq!(queued.lock().unwrap().len(), 1);
        let job = queued.lock().unwrap().remove(0);
        job();
        assert_eq!(*writer.calls.lock().unwrap(), 1);
        assert_eq!(service.today().unwrap().sentences.len(), 3);
    }

    #[test]
    fn a_take_is_checked_against_its_sentence_and_recorded_once() {
        let (service, _, _) = service(vec![good()]);
        prepare(&service);
        let take = service.check_take(1, "it helped me calm").unwrap();
        assert_eq!((take.heard, take.total), (4, 5));
        service.check_take(1, "it helped me stay calm").unwrap();
        service.check_take(0, "").unwrap();
        assert_eq!(service.today().unwrap().shadowed, 2);
    }

    #[test]
    fn checking_without_a_ready_answer_or_with_a_bad_index_is_refused() {
        let (service, _, _) = service(vec![good()]);
        assert!(matches!(
            service.check_take(0, "hello"),
            Err(ModelAnswerError::NotReady)
        ));
        prepare(&service);
        assert!(matches!(
            service.check_take(7, "hello"),
            Err(ModelAnswerError::UnknownSentence)
        ));
    }

    #[test]
    fn a_correct_gap_is_counted_once_and_a_wrong_one_not_at_all() {
        let (service, _, _) = service(vec![good()]);
        prepare(&service);
        let view = service.today().unwrap();
        assert_eq!(view.gaps.len(), 1);
        assert_eq!(view.gaps[0].phrase, "keep track of");
        let wrong = service.check_gap(0, "keep up with").unwrap();
        assert!(!wrong.correct);
        assert_eq!(wrong.answer, "kept track of");
        assert_eq!(service.today().unwrap().caught, 0);
        assert!(service.check_gap(0, "Keep track of.").unwrap().correct);
        assert!(service.check_gap(0, "kept track of").unwrap().correct);
        assert_eq!(service.today().unwrap().caught, 1);
    }

    #[test]
    fn a_gap_check_without_a_ready_answer_or_with_a_bad_index_is_refused() {
        let (service, _, _) = service(vec![good()]);
        assert!(matches!(
            service.check_gap(0, "x"),
            Err(ModelAnswerError::NotReady)
        ));
        prepare(&service);
        assert!(matches!(
            service.check_gap(5, "x"),
            Err(ModelAnswerError::UnknownSentence)
        ));
    }
}
