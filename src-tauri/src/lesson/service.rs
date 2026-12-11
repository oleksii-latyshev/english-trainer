use super::{
    domain::{retell_rounds, DailyLessonView, Lesson, LessonStep, RetellPlan, StepEvidence},
    error::LessonError,
    ports::{LessonSources, LessonStore},
};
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

    pub fn start(&self) -> Result<DailyLessonView, LessonError> {
        let day = self.store.today()?;
        let lesson = match self.store.load(&day)? {
            Some(existing) => existing,
            None => {
                let created = Lesson::new(day, self.sources.has_fix_items()?);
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
        self.change(|lesson| lesson.complete(step, evidence))
    }

    pub fn skip(&self, step: LessonStep) -> Result<DailyLessonView, LessonError> {
        self.change(|lesson| lesson.skip(step))
    }

    fn change(
        &self,
        apply: impl FnOnce(&mut Lesson) -> Result<(), super::domain::StepError>,
    ) -> Result<DailyLessonView, LessonError> {
        let day = self.store.today()?;
        let mut lesson = self.store.load(&day)?.ok_or(LessonError::NoLessonToday)?;
        let before = lesson.clone();
        apply(&mut lesson)?;
        if lesson != before {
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
        Ok(DailyLessonView::new(lesson, retell))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::{
        domain::{LessonPace, StepStatus},
        ports::PaceReading,
    };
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
        pace: PaceReading,
    }

    impl LessonSources for FakeSources {
        fn has_fix_items(&self) -> Result<bool, LessonError> {
            Ok(self.due)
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
        let store = MemoryStore::default();
        (
            LessonService::new(store.clone(), FakeSources { due, pace }),
            store,
        )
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
        service.start().unwrap();
        service.skip(LessonStep::FixYesterday).unwrap();
        let again = service.start().unwrap();
        assert_eq!(again.current, LessonStep::Talk);
        assert_eq!(*store.saves.lock().unwrap(), 2);
    }

    #[test]
    fn a_lesson_with_nothing_to_fix_skips_fix_yesterday() {
        let (service, _) = service(false, slow());
        let view = service.start().unwrap();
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
        service.start().unwrap();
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
        service.start().unwrap();
        service.complete(LessonStep::Talk, talk(4)).unwrap();
        let saves = *store.saves.lock().unwrap();
        service.complete(LessonStep::Talk, talk(4)).unwrap();
        assert_eq!(*store.saves.lock().unwrap(), saves);
    }

    #[test]
    fn the_retell_uses_the_conversation_topic_and_three_short_rounds_when_pace_is_low() {
        let (service, _) = service(false, slow());
        service.start().unwrap();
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
        service.start().unwrap();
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
        service.start().unwrap();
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
}
