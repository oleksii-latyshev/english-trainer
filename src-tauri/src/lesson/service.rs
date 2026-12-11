use super::{
    domain::{
        retell_rounds, DailyLessonView, Lesson, LessonLength, LessonPhrase, LessonStep, RetellPlan,
        SayAgainView,
        StepEvidence, StepStatus, TomorrowFix,
    },
    error::LessonError,
    ports::{LessonSources, LessonStore},
};
use crate::mistakes::FixHeard;
use std::sync::Arc;

#[derive(Clone)]
pub struct LessonService {
    store: Arc<dyn LessonStore>,
    sources: Arc<dyn LessonSources>,
}

impl LessonService {
    pub fn new(store: impl LessonStore + 'static, sources: impl LessonSources + 'static) -> Self {
        Self {
            store: Arc::new(store),
            sources: Arc::new(sources),
        }
    }

    pub fn today(&self) -> Result<Option<DailyLessonView>, LessonError> {
        let day = self.store.today()?;
        self.store
            .load(&day)?
            .map(|lesson| self.view(&lesson))
            .transpose()
    }

    pub fn start(&self, length: LessonLength) -> Result<DailyLessonView, LessonError> {
        let day = self.store.today()?;
        let lesson = match self.store.load(&day)? {
            Some(existing) => existing,
            None => {
                let created = Lesson::new(
                    day,
                    self.sources.has_fix_items()?,
                    self.sources.has_phrases()?,
                    length,
                );
                self.store.save(&created)?;
                created
            }
        };
        self.view(&lesson)
    }

    pub fn complete(
        &self,
        step: LessonStep,
        evidence: StepEvidence,
    ) -> Result<DailyLessonView, LessonError> {
        self.change(
            |lesson| lesson.complete(step, evidence),
            |lesson| match step {
                LessonStep::Retell => self.record_came_back(lesson),
                _ => Ok(()),
            },
        )
    }

    pub fn skip(&self, step: LessonStep) -> Result<DailyLessonView, LessonError> {
        self.change(|lesson| lesson.skip(step), |_| Ok(()))
    }

    fn change(
        &self,
        apply: impl FnOnce(&mut Lesson) -> Result<(), super::domain::StepError>,
        on_change: impl FnOnce(&Lesson) -> Result<(), LessonError>,
    ) -> Result<DailyLessonView, LessonError> {
        let day = self.store.today()?;
        let mut lesson = self.store.load(&day)?.ok_or(LessonError::NoLessonToday)?;
        let before = lesson.clone();
        apply(&mut lesson)?;
        if lesson != before {
            on_change(&lesson)?;
            self.store.save(&lesson)?;
        }
        self.view(&lesson)
    }

    fn view(&self, lesson: &Lesson) -> Result<DailyLessonView, LessonError> {
        let pace = self.sources.pace()?;
        let conversation_prompt = match lesson.session_id {
            Some(session_id) => self.sources.conversation_prompt(session_id)?,
            None => None,
        };
        let from_conversation = conversation_prompt.is_some();
        let retell = RetellPlan {
            prompt: conversation_prompt.unwrap_or_else(|| self.sources.fallback_prompt()),
            from_conversation,
            round_seconds: retell_rounds(pace.is_below_target),
            pace: pace.pace,
            is_below_target: pace.is_below_target,
        };
        let say_again = self.say_again(lesson)?;
        let phrases = self.phrases(lesson)?;
        let tomorrow = self.tomorrow(lesson, say_again.as_ref())?;
        Ok(DailyLessonView::new(
            lesson, retell, say_again, phrases, tomorrow,
        ))
    }

    fn say_again(&self, lesson: &Lesson) -> Result<Option<SayAgainView>, LessonError> {
        let (true, Some(session_id), Some(retell_session_id), Some(pace_after)) = (
            lesson.retell == StepStatus::Done,
            lesson.session_id,
            lesson.retell_session_id,
            lesson.retell_words_per_minute,
        ) else {
            return Ok(None);
        };
        Ok(Some(SayAgainView {
            pace_before: self.sources.conversation_pace(session_id)?,
            pace_after,
            fixes: self.sources.heard_again(session_id, retell_session_id)?,
        }))
    }

    fn phrases(&self, lesson: &Lesson) -> Result<Vec<LessonPhrase>, LessonError> {
        let Some(session_id) = lesson.session_id else {
            return Ok(Vec::new());
        };
        let retell_session_id = lesson
            .retell_session_id
            .filter(|_| lesson.retell == StepStatus::Done);
        self.sources.phrases(session_id, retell_session_id)
    }

    fn record_came_back(&self, lesson: &Lesson) -> Result<(), LessonError> {
        let Some(say_again) = self.say_again(lesson)? else {
            return Ok(());
        };
        let came_back = came_back_ids(&say_again);
        if came_back.is_empty() {
            return Ok(());
        }
        self.sources.came_back(&came_back)
    }

    fn tomorrow(
        &self,
        lesson: &Lesson,
        say_again: Option<&SayAgainView>,
    ) -> Result<Vec<TomorrowFix>, LessonError> {
        if lesson.current() != LessonStep::Result {
            return Ok(Vec::new());
        }
        let came_back = say_again.map(came_back_ids).unwrap_or_default();
        let mut fixes = self.sources.tomorrow()?;
        for fix in &mut fixes {
            fix.came_back = came_back.contains(&fix.mistake_id);
        }
        Ok(fixes)
    }
}

fn came_back_ids(say_again: &SayAgainView) -> Vec<u64> {
    say_again
        .fixes
        .iter()
        .filter(|fix| fix.heard == FixHeard::CameBack)
        .map(|fix| fix.mistake_id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::{
        domain::{LessonPace, StepStatus},
        ports::PaceReading,
    };
    use crate::mistakes::HeardFix;
    use std::sync::Mutex;

    #[derive(Clone, Default)]
    struct MemoryStore {
        lesson: Arc<Mutex<Option<Lesson>>>,
        saves: Arc<Mutex<u32>>,
    }

    impl LessonStore for MemoryStore {
        fn today(&self) -> Result<String, LessonError> {
            Ok("2026-12-09".into())
        }

        fn load(&self, day: &str) -> Result<Option<Lesson>, LessonError> {
            Ok(self
                .lesson
                .lock()
                .unwrap()
                .clone()
                .filter(|lesson| lesson.day == day))
        }

        fn save(&self, lesson: &Lesson) -> Result<(), LessonError> {
            *self.lesson.lock().unwrap() = Some(lesson.clone());
            *self.saves.lock().unwrap() += 1;
            Ok(())
        }
    }

    struct FakeSources {
        due: bool,
        phrases: bool,
        pace: PaceReading,
        came_back_calls: Arc<Mutex<Vec<Vec<u64>>>>,
    }

    fn heard_fix(mistake_id: u64, heard: FixHeard) -> HeardFix {
        HeardFix {
            mistake_id,
            said: "I have went.".into(),
            corrected: "I went.".into(),
            heard,
        }
    }

    impl LessonSources for FakeSources {
        fn has_fix_items(&self) -> Result<bool, LessonError> {
            Ok(self.due)
        }

        fn has_phrases(&self) -> Result<bool, LessonError> {
            Ok(self.phrases)
        }

        fn pace(&self) -> Result<PaceReading, LessonError> {
            Ok(self.pace)
        }

        fn conversation_prompt(&self, session_id: u64) -> Result<Option<String>, LessonError> {
            Ok((session_id == 4).then(|| "Earlier you were asked: Where?".to_string()))
        }

        fn fallback_prompt(&self) -> String {
            "Tell me about a bug you chased recently.".into()
        }

        fn conversation_pace(&self, session_id: u64) -> Result<Option<u32>, LessonError> {
            Ok((session_id == 4).then_some(87))
        }

        fn heard_again(
            &self,
            _session_id: u64,
            _retell_session_id: u64,
        ) -> Result<Vec<HeardFix>, LessonError> {
            Ok(vec![
                heard_fix(1, FixHeard::Kept),
                heard_fix(2, FixHeard::CameBack),
                heard_fix(3, FixHeard::NotSaid),
            ])
        }

        fn phrases(
            &self,
            session_id: u64,
            retell_session_id: Option<u64>,
        ) -> Result<Vec<LessonPhrase>, LessonError> {
            Ok(vec![LessonPhrase {
                phrase: "sort out".into(),
                meaning: "To fix a problem.".into(),
                in_conversation: Some(format!("Conversation {session_id}.")),
                in_say_again: retell_session_id.map(|id| format!("Say it again {id}.")),
            }])
        }

        fn came_back(&self, mistake_ids: &[u64]) -> Result<(), LessonError> {
            self.came_back_calls
                .lock()
                .unwrap()
                .push(mistake_ids.to_vec());
            Ok(())
        }

        fn tomorrow(&self) -> Result<Vec<TomorrowFix>, LessonError> {
            Ok([1, 2]
                .into_iter()
                .map(|mistake_id| TomorrowFix {
                    mistake_id,
                    said: "I have went.".into(),
                    corrected: "I went.".into(),
                    came_back: false,
                })
                .collect())
        }
    }

    fn slow() -> PaceReading {
        PaceReading {
            pace: Some(LessonPace {
                recent: 87,
                target: 120,
            }),
            is_below_target: true,
        }
    }

    fn service(due: bool, pace: PaceReading) -> (LessonService, MemoryStore) {
        let (service, store, _) = service_with_calls(due, pace);
        (service, store)
    }

    fn service_with_calls(
        due: bool,
        pace: PaceReading,
    ) -> (LessonService, MemoryStore, Arc<Mutex<Vec<Vec<u64>>>>) {
        let store = MemoryStore::default();
        let came_back_calls = Arc::new(Mutex::default());
        (
            LessonService::new(
                store.clone(),
                FakeSources {
                    due,
                    phrases: false,
                    pace,
                    came_back_calls: came_back_calls.clone(),
                },
            ),
            store,
            came_back_calls,
        )
    }

    fn retold() -> StepEvidence {
        StepEvidence {
            session_id: Some(9),
            words_per_minute: Some(104),
        }
    }

    fn talk(session_id: u64) -> StepEvidence {
        StepEvidence {
            session_id: Some(session_id),
            words_per_minute: None,
        }
    }

    #[test]
    fn there_is_no_lesson_until_one_is_started() {
        let (service, _) = service(true, slow());
        assert_eq!(service.today().unwrap(), None);
    }

    #[test]
    fn starting_twice_returns_the_same_lesson_without_resetting_it() {
        let (service, store) = service(true, slow());
        service.start(LessonLength::Standard).unwrap();
        service.skip(LessonStep::FixYesterday).unwrap();
        let again = service.start(LessonLength::Standard).unwrap();
        assert_eq!(again.current, LessonStep::Talk);
        assert_eq!(*store.saves.lock().unwrap(), 2);
    }

    #[test]
    fn a_lesson_with_nothing_to_fix_skips_fix_yesterday() {
        let (service, _) = service(false, slow());
        let view = service.start(LessonLength::Standard).unwrap();
        assert_eq!(view.current, LessonStep::Talk);
        assert_eq!(view.steps[0].status, StepStatus::NotNeeded);
    }

    #[test]
    fn completing_without_a_started_lesson_is_an_error() {
        let (service, _) = service(true, slow());
        assert!(matches!(
            service.skip(LessonStep::FixYesterday),
            Err(LessonError::NoLessonToday)
        ));
    }

    #[test]
    fn a_wrong_step_is_refused_and_nothing_is_saved() {
        let (service, store) = service(true, slow());
        service.start(LessonLength::Standard).unwrap();
        let saves = *store.saves.lock().unwrap();
        assert!(matches!(
            service.complete(LessonStep::Talk, talk(4)),
            Err(LessonError::Step(_))
        ));
        assert_eq!(*store.saves.lock().unwrap(), saves);
    }

    #[test]
    fn completing_a_done_step_again_saves_nothing() {
        let (service, store) = service(false, slow());
        service.start(LessonLength::Standard).unwrap();
        service.complete(LessonStep::Talk, talk(4)).unwrap();
        let saves = *store.saves.lock().unwrap();
        service.complete(LessonStep::Talk, talk(4)).unwrap();
        assert_eq!(*store.saves.lock().unwrap(), saves);
    }

    #[test]
    fn the_retell_uses_the_conversation_topic_and_three_short_rounds_when_pace_is_low() {
        let (service, _) = service(false, slow());
        service.start(LessonLength::Standard).unwrap();
        let view = service.complete(LessonStep::Talk, talk(4)).unwrap();
        assert!(view.retell.from_conversation);
        assert_eq!(view.retell.prompt, "Earlier you were asked: Where?");
        assert_eq!(view.retell.round_seconds, [120, 90, 60]);
        assert_eq!(view.retell.pace.map(|pace| pace.recent), Some(87));
    }

    #[test]
    fn the_retell_falls_back_to_a_fresh_prompt_and_one_round_when_talk_was_skipped() {
        let on_target = PaceReading {
            pace: None,
            is_below_target: false,
        };
        let (service, _) = service(false, on_target);
        service.start(LessonLength::Standard).unwrap();
        let view = service.skip(LessonStep::Talk).unwrap();
        assert!(!view.retell.from_conversation);
        assert_eq!(
            view.retell.prompt,
            "Tell me about a bug you chased recently."
        );
        assert_eq!(view.retell.round_seconds, [120]);
        assert_eq!(view.retell.pace, None);
        assert_eq!(view.current, LessonStep::Retell);
    }

    #[test]
    fn finishing_the_retell_ends_the_lesson_with_its_pace() {
        let (service, _) = service(false, slow());
        service.start(LessonLength::Standard).unwrap();
        service.skip(LessonStep::Talk).unwrap();
        let view = service
            .complete(
                LessonStep::Retell,
                StepEvidence {
                    session_id: Some(9),
                    words_per_minute: Some(101),
                },
            )
            .unwrap();
        assert_eq!(view.current, LessonStep::Result);
        assert_eq!(view.retell_words_per_minute, Some(101));
    }

    fn talk_through_lock_in(service: &LessonService) -> DailyLessonView {
        service.complete(LessonStep::Talk, talk(4)).unwrap();
        service
            .complete(LessonStep::Debrief, StepEvidence::default())
            .unwrap();
        service
            .complete(LessonStep::LockIn, StepEvidence::default())
            .unwrap()
    }

    #[test]
    fn say_again_compares_the_pace_and_lists_what_was_heard() {
        let (service, _) = service(false, slow());
        service.start(LessonLength::Standard).unwrap();
        let before = talk_through_lock_in(&service);
        assert_eq!(before.say_again, None);
        let view = service.complete(LessonStep::Retell, retold()).unwrap();
        let say_again = view.say_again.unwrap();
        assert_eq!(say_again.pace_before, Some(87));
        assert_eq!(say_again.pace_after, 104);
        assert_eq!(say_again.fixes.len(), 3);
    }

    #[test]
    fn the_fixes_that_came_back_miss_a_step_once() {
        let (service, _, calls) = service_with_calls(false, slow());
        service.start(LessonLength::Standard).unwrap();
        talk_through_lock_in(&service);
        service.complete(LessonStep::Retell, retold()).unwrap();
        service.complete(LessonStep::Retell, retold()).unwrap();
        service.today().unwrap();
        assert_eq!(*calls.lock().unwrap(), vec![vec![2]]);
    }

    #[test]
    fn tomorrow_waits_for_the_result_and_marks_what_came_back() {
        let (service, _) = service(false, slow());
        service.start(LessonLength::Standard).unwrap();
        let talking = talk_through_lock_in(&service);
        assert!(talking.tomorrow.is_empty());
        let view = service.complete(LessonStep::Retell, retold()).unwrap();
        let marks: Vec<(u64, bool)> = view
            .tomorrow
            .iter()
            .map(|fix| (fix.mistake_id, fix.came_back))
            .collect();
        assert_eq!(marks, [(1, false), (2, true)]);
    }

    #[test]
    fn the_phrases_follow_the_conversation_then_say_it_again() {
        let (service, _) = service(false, slow());
        let started = service.start(LessonLength::Standard).unwrap();
        assert!(started.phrases.is_empty());
        let talked = talk_through_lock_in(&service);
        assert_eq!(
            talked.phrases[0].in_conversation.as_deref(),
            Some("Conversation 4.")
        );
        assert_eq!(talked.phrases[0].in_say_again, None);
        let view = service.complete(LessonStep::Retell, retold()).unwrap();
        assert_eq!(
            view.phrases[0].in_say_again.as_deref(),
            Some("Say it again 9.")
        );
    }

    #[test]
    fn starting_again_keeps_the_length_the_lesson_was_created_with() {
        let (service, _) = service(false, slow());
        service.start(LessonLength::Long).unwrap();
        let again = service.start(LessonLength::Standard).unwrap();
        assert_eq!(again.length, LessonLength::Long);
    }

    #[test]
    fn a_long_lesson_goes_through_listen_and_write_before_the_result() {
        let (service, _) = service(false, slow());
        let started = service.start(LessonLength::Long).unwrap();
        assert_eq!(started.current, LessonStep::Listen);
        service
            .complete(LessonStep::Listen, StepEvidence::default())
            .unwrap();
        talk_through_lock_in(&service);
        let retold = service.complete(LessonStep::Retell, retold()).unwrap();
        assert_eq!(retold.current, LessonStep::Write);
        assert!(retold.tomorrow.is_empty());
        let done = service
            .complete(LessonStep::Write, StepEvidence::default())
            .unwrap();
        assert_eq!(done.current, LessonStep::Result);
    }

    #[test]
    fn a_standard_lesson_view_leaves_out_listen_and_write() {
        let (service, _) = service(false, slow());
        let view = service.start(LessonLength::Standard).unwrap();
        assert!(view
            .steps
            .iter()
            .all(|step| step.step != LessonStep::Listen && step.step != LessonStep::Write));
    }
}
