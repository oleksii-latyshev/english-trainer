use super::{
    constructions::{construction_for_day, find_construction, uses_construction, ConstructionCard},
    domain::{
        decide_nudge, next_nudge_kind, nudge_body, nudge_has_expired, snooze_until,
        CheckInSettings, NudgeDecision,
    },
    error::CheckInError,
    ports::{
        CheckInStore, FocusSource, LocalClock, Nudger, PhraseMemory, ReviewShelf, SelfTalkCoach,
        SurroundingsProbe, WidgetShelf,
    },
    self_talk::{spoken_part, validate_fixes, SelfTalkResult},
    widget::{widget_snapshot, WidgetSnapshot},
};
use serde::Serialize;
use std::sync::{Arc, Mutex};
use ts_rs::TS;

pub const SNOOZE_MINUTES: u16 = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct FocusCard {
    pub title: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CheckInOverview {
    pub settings: CheckInSettings,
    pub construction: ConstructionCard,
    pub focus: Option<FocusCard>,
    pub snoozed_until_ms: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ConstructionAttempt {
    pub used: bool,
    pub saved: bool,
}

pub struct CheckInPorts {
    pub store: Arc<dyn CheckInStore>,
    pub clock: Arc<dyn LocalClock>,
    pub surroundings: Arc<dyn SurroundingsProbe>,
    pub nudger: Arc<dyn Nudger>,
    pub memory: Arc<dyn PhraseMemory>,
    pub focus: Arc<dyn FocusSource>,
    pub widget: Arc<dyn WidgetShelf>,
    pub coach: Arc<dyn SelfTalkCoach>,
    pub review: Arc<dyn ReviewShelf>,
}

#[derive(Clone)]
pub struct CheckInService {
    ports: Arc<CheckInPorts>,
    state_lock: Arc<Mutex<()>>,
    shown_on_widget: Arc<Mutex<Option<WidgetSnapshot>>>,
}

impl CheckInService {
    pub fn new(ports: CheckInPorts) -> Self {
        Self {
            ports: Arc::new(ports),
            state_lock: Arc::new(Mutex::new(())),
            shown_on_widget: Arc::new(Mutex::new(None)),
        }
    }

    fn locked<T>(
        &self,
        work: impl FnOnce(&CheckInPorts) -> Result<T, CheckInError>,
    ) -> Result<T, CheckInError> {
        let _guard = self
            .state_lock
            .lock()
            .map_err(|_| CheckInError::storage("lock")(std::io::Error::other("poisoned")))?;
        work(&self.ports)
    }

    pub fn save_settings(
        &self,
        settings: CheckInSettings,
    ) -> Result<CheckInSettings, CheckInError> {
        if !settings.is_valid() {
            return Err(CheckInError::InvalidSettings);
        }
        self.locked(|ports| {
            ports.store.save_settings(&settings)?;
            if settings.nudges {
                ports.nudger.ask_permission();
            } else {
                ports.nudger.withdraw();
            }
            Ok(settings)
        })
    }

    pub fn overview(&self) -> Result<CheckInOverview, CheckInError> {
        let moment = self.ports.clock.now()?;
        let state = self.ports.store.state()?;
        Ok(CheckInOverview {
            settings: self.ports.store.settings()?,
            construction: construction_for_day(moment.local_day).into(),
            focus: self.ports.focus.current_focus()?,
            snoozed_until_ms: state
                .snoozed_until_ms
                .filter(|until| *until > moment.epoch_ms),
        })
    }

    pub fn snooze(&self) -> Result<(), CheckInError> {
        self.locked(|ports| {
            let now = ports.clock.now()?.epoch_ms;
            let mut state = ports.store.state()?;
            state.snoozed_until_ms = Some(snooze_until(now, SNOOZE_MINUTES));
            ports.store.save_state(&state)?;
            ports.nudger.withdraw();
            Ok(())
        })
    }

    pub fn practised(&self) -> Result<(), CheckInError> {
        self.locked(|ports| {
            let now = ports.clock.now()?.epoch_ms;
            let mut state = ports.store.state()?;
            state.last_practice_ms = Some(now);
            ports.store.save_state(&state)?;
            ports.nudger.withdraw();
            Ok(())
        })
    }

    pub fn try_construction(
        &self,
        construction_id: &str,
        sentence: &str,
    ) -> Result<ConstructionAttempt, CheckInError> {
        let construction =
            find_construction(construction_id).ok_or(CheckInError::UnknownConstruction)?;
        if sentence.trim().is_empty() {
            return Err(CheckInError::EmptyAnswer);
        }
        let used = uses_construction(construction, sentence);
        if used {
            self.ports
                .memory
                .remember(construction.phrase, construction.meaning)?;
        }
        Ok(ConstructionAttempt { used, saved: used })
    }

    pub fn self_talk(&self, transcript: &str) -> Result<SelfTalkResult, CheckInError> {
        let transcript = spoken_part(transcript).ok_or(CheckInError::EmptyAnswer)?;
        let native_language = self.ports.review.native_language()?;
        let raw = self.ports.coach.find_fixes(&transcript, &native_language)?;
        let fixes = validate_fixes(raw, &transcript, &native_language);
        self.ports
            .review
            .keep(&fixes, self.ports.clock.now()?.epoch_ms)?;
        self.practised()?;
        Ok(SelfTalkResult { fixes })
    }

    pub fn refresh_widget(&self) -> Result<bool, CheckInError> {
        let moment = self.ports.clock.now()?;
        let snapshot = widget_snapshot(
            construction_for_day(moment.local_day),
            &self.ports.memory.due()?,
        );
        let mut shown = self
            .shown_on_widget
            .lock()
            .map_err(|_| CheckInError::storage("lock")(std::io::Error::other("poisoned")))?;
        if shown.as_ref() == Some(&snapshot) {
            return Ok(false);
        }
        self.ports.widget.show(&snapshot)?;
        *shown = Some(snapshot);
        Ok(true)
    }

    pub fn tick(&self) -> Result<NudgeDecision, CheckInError> {
        self.locked(|ports| {
            let moment = ports.clock.now()?;
            let settings = ports.store.settings()?;
            let mut state = ports.store.state()?;
            if nudge_has_expired(&state, moment.epoch_ms) {
                ports.nudger.withdraw();
            }
            let decision =
                decide_nudge(&settings, &state, moment, ports.surroundings.surroundings());
            if decision == NudgeDecision::Nudge {
                let kind = next_nudge_kind(&state);
                let construction = construction_for_day(moment.local_day);
                ports.nudger.nudge(&nudge_body(kind, construction.phrase));
                state.last_nudge_ms = Some(moment.epoch_ms);
                state.last_nudge_kind = Some(kind);
                ports.store.save_state(&state)?;
            }
            Ok(decision)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_in::constructions::CONSTRUCTIONS;
    use crate::check_in::domain::{
        Hold, Moment, NudgeKind, NudgeState, Surroundings, NUDGE_SHELF_LIFE_MS,
    };
    use crate::check_in::self_talk::SelfTalkFix;
    use crate::check_in::widget::{DueMemory, DuePhrase};
    use serde_json::{json, Value};

    const HOUR: i64 = 60 * 60 * 1000;

    #[derive(Default)]
    struct Fake {
        settings: Mutex<CheckInSettings>,
        state: Mutex<NudgeState>,
        now: Mutex<i64>,
        full_screen: Mutex<bool>,
        nudges: Mutex<Vec<String>>,
        permission_asks: Mutex<u32>,
        withdrawals: Mutex<u32>,
        remembered: Mutex<Vec<(String, String)>>,
        due: Mutex<DueMemory>,
        widget_shows: Mutex<Vec<WidgetSnapshot>>,
        coach_reply: Mutex<Option<Value>>,
        coached: Mutex<Vec<(String, String)>>,
        kept: Mutex<Vec<(SelfTalkFix, i64)>>,
    }

    impl CheckInStore for Fake {
        fn settings(&self) -> Result<CheckInSettings, CheckInError> {
            Ok(*self.settings.lock().unwrap())
        }
        fn save_settings(&self, settings: &CheckInSettings) -> Result<(), CheckInError> {
            *self.settings.lock().unwrap() = *settings;
            Ok(())
        }
        fn state(&self) -> Result<NudgeState, CheckInError> {
            Ok(*self.state.lock().unwrap())
        }
        fn save_state(&self, state: &NudgeState) -> Result<(), CheckInError> {
            *self.state.lock().unwrap() = *state;
            Ok(())
        }
    }

    impl LocalClock for Fake {
        fn now(&self) -> Result<Moment, CheckInError> {
            let epoch_ms = *self.now.lock().unwrap();
            Ok(Moment {
                epoch_ms,
                local_day: epoch_ms / (24 * HOUR),
                minute_of_day: 14 * 60,
                is_weekend: false,
            })
        }
    }

    impl SurroundingsProbe for Fake {
        fn surroundings(&self) -> Surroundings {
            Surroundings {
                full_screen_app_in_front: *self.full_screen.lock().unwrap(),
            }
        }
    }

    impl Nudger for Fake {
        fn ask_permission(&self) {
            *self.permission_asks.lock().unwrap() += 1;
        }
        fn nudge(&self, body: &str) {
            self.nudges.lock().unwrap().push(body.into());
        }
        fn withdraw(&self) {
            *self.withdrawals.lock().unwrap() += 1;
        }
    }

    impl PhraseMemory for Fake {
        fn remember(&self, phrase: &str, meaning: &str) -> Result<(), CheckInError> {
            self.remembered
                .lock()
                .unwrap()
                .push((phrase.into(), meaning.into()));
            Ok(())
        }
        fn due(&self) -> Result<DueMemory, CheckInError> {
            Ok(self.due.lock().unwrap().clone())
        }
    }

    impl WidgetShelf for Fake {
        fn show(&self, snapshot: &WidgetSnapshot) -> Result<(), CheckInError> {
            self.widget_shows.lock().unwrap().push(snapshot.clone());
            Ok(())
        }
    }

    impl SelfTalkCoach for Fake {
        fn find_fixes(
            &self,
            transcript: &str,
            native_language: &str,
        ) -> Result<Value, CheckInError> {
            self.coached
                .lock()
                .unwrap()
                .push((transcript.into(), native_language.into()));
            self.coach_reply
                .lock()
                .unwrap()
                .clone()
                .ok_or(CheckInError::CoachFailed)
        }
    }

    impl ReviewShelf for Fake {
        fn native_language(&self) -> Result<String, CheckInError> {
            Ok("ru".into())
        }
        fn keep(&self, fixes: &[SelfTalkFix], now_ms: i64) -> Result<(), CheckInError> {
            self.kept
                .lock()
                .unwrap()
                .extend(fixes.iter().cloned().map(|fix| (fix, now_ms)));
            Ok(())
        }
    }

    impl FocusSource for Fake {
        fn current_focus(&self) -> Result<Option<FocusCard>, CheckInError> {
            Ok(Some(FocusCard {
                title: "Past simple".into(),
                summary: "Finished actions".into(),
            }))
        }
    }

    fn service() -> (CheckInService, Arc<Fake>) {
        let fake = Arc::new(Fake::default());
        *fake.now.lock().unwrap() = 1_000 * HOUR;
        let service = CheckInService::new(CheckInPorts {
            store: fake.clone(),
            clock: fake.clone(),
            surroundings: fake.clone(),
            nudger: fake.clone(),
            memory: fake.clone(),
            focus: fake.clone(),
            widget: fake.clone(),
            coach: fake.clone(),
            review: fake.clone(),
        });
        (service, fake)
    }

    fn turn_on(service: &CheckInService) {
        service
            .save_settings(CheckInSettings {
                nudges: true,
                ..CheckInSettings::default()
            })
            .unwrap();
    }

    fn advance(fake: &Fake, by: i64) {
        *fake.now.lock().unwrap() += by;
    }

    #[test]
    fn nothing_is_sent_until_nudges_are_turned_on() {
        let (service, fake) = service();
        assert_eq!(
            service.tick().unwrap(),
            NudgeDecision::Hold(Hold::NudgesOff)
        );
        assert!(fake.nudges.lock().unwrap().is_empty());
    }

    #[test]
    fn nudges_wait_out_the_interval_and_alternate_the_construction_with_self_talk() {
        let (service, fake) = service();
        turn_on(&service);
        assert_eq!(service.tick().unwrap(), NudgeDecision::Nudge);
        advance(&fake, HOUR);
        assert_eq!(service.tick().unwrap(), NudgeDecision::Hold(Hold::TooSoon));
        advance(&fake, HOUR);
        assert_eq!(service.tick().unwrap(), NudgeDecision::Nudge);
        advance(&fake, 2 * HOUR);
        assert_eq!(service.tick().unwrap(), NudgeDecision::Nudge);
        let phrase = construction_for_day(1_004 / 24).phrase;
        assert_eq!(
            *fake.nudges.lock().unwrap(),
            vec![
                nudge_body(NudgeKind::Construction, phrase),
                nudge_body(NudgeKind::SelfTalk, phrase),
                nudge_body(NudgeKind::Construction, phrase)
            ]
        );
    }

    #[test]
    fn a_held_self_talk_nudge_waits_for_full_screen_and_snooze_to_pass() {
        let (service, fake) = service();
        turn_on(&service);
        service.tick().unwrap();
        advance(&fake, 2 * HOUR);
        *fake.full_screen.lock().unwrap() = true;
        assert_eq!(
            service.tick().unwrap(),
            NudgeDecision::Hold(Hold::FullScreen)
        );
        *fake.full_screen.lock().unwrap() = false;
        service.snooze().unwrap();
        assert_eq!(service.tick().unwrap(), NudgeDecision::Hold(Hold::Snoozed));
        advance(&fake, HOUR);
        assert_eq!(service.tick().unwrap(), NudgeDecision::Nudge);
        assert_eq!(
            fake.nudges.lock().unwrap().last().cloned(),
            Some(nudge_body(
                NudgeKind::SelfTalk,
                construction_for_day(1_003 / 24).phrase
            ))
        );
    }

    fn coach_says(fake: &Fake, reply: Value) {
        *fake.coach_reply.lock().unwrap() = Some(reply);
    }

    fn one_fix() -> Value {
        json!({ "fixes": [{
            "said": "I explain the team what changed",
            "better": "I explain to the team what changed",
            "why": "Explain takes to before the person. You explain something to someone.",
            "contrast": [
                {"label": "Use", "sentence": "I explain to the team what changed."},
                {"label": "Not", "sentence": "I explain the team what changed."}
            ],
            "calque_source": "объясняю команде"
        }]})
    }

    #[test]
    fn self_talk_keeps_the_checked_fixes_for_review_and_counts_as_practice() {
        let (service, fake) = service();
        turn_on(&service);
        coach_says(&fake, one_fix());
        let result = service
            .self_talk("  So now   I explain the team what changed in the API. ")
            .unwrap();
        assert_eq!(result.fixes.len(), 1);
        assert_eq!(result.fixes[0].better, "I explain to the team what changed");
        assert_eq!(
            *fake.coached.lock().unwrap(),
            vec![(
                "So now I explain the team what changed in the API.".to_string(),
                "ru".to_string()
            )]
        );
        let kept = fake.kept.lock().unwrap();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0], (result.fixes[0].clone(), 1_000 * HOUR));
        assert_eq!(
            fake.state.lock().unwrap().last_practice_ms,
            Some(1_000 * HOUR)
        );
        assert_eq!(service.tick().unwrap(), NudgeDecision::Hold(Hold::TooSoon));
    }

    #[test]
    fn self_talk_with_nothing_to_fix_saves_nothing_and_still_counts() {
        let (service, fake) = service();
        coach_says(&fake, json!({ "fixes": [] }));
        let result = service.self_talk("I am fixing a flaky test.").unwrap();
        assert!(result.fixes.is_empty());
        assert!(fake.kept.lock().unwrap().is_empty());
        assert!(fake.state.lock().unwrap().last_practice_ms.is_some());
    }

    #[test]
    fn empty_self_talk_is_rejected_and_a_failed_review_keeps_nothing() {
        let (service, fake) = service();
        assert!(matches!(
            service.self_talk("   "),
            Err(CheckInError::EmptyAnswer)
        ));
        assert!(fake.coached.lock().unwrap().is_empty());
        assert!(matches!(
            service.self_talk("I am writing a migration."),
            Err(CheckInError::CoachFailed)
        ));
        assert!(fake.kept.lock().unwrap().is_empty());
        assert_eq!(fake.state.lock().unwrap().last_practice_ms, None);
    }

    #[test]
    fn an_unanswered_nudge_is_withdrawn_after_its_shelf_life() {
        let (service, fake) = service();
        turn_on(&service);
        service.tick().unwrap();
        let before = *fake.withdrawals.lock().unwrap();
        advance(&fake, NUDGE_SHELF_LIFE_MS);
        service.tick().unwrap();
        assert_eq!(*fake.withdrawals.lock().unwrap(), before + 1);
    }

    #[test]
    fn full_screen_holds_and_the_nudge_comes_once_it_is_gone() {
        let (service, fake) = service();
        turn_on(&service);
        *fake.full_screen.lock().unwrap() = true;
        assert_eq!(
            service.tick().unwrap(),
            NudgeDecision::Hold(Hold::FullScreen)
        );
        *fake.full_screen.lock().unwrap() = false;
        assert_eq!(service.tick().unwrap(), NudgeDecision::Nudge);
    }

    #[test]
    fn snooze_withdraws_the_nudge_and_holds_for_an_hour() {
        let (service, fake) = service();
        turn_on(&service);
        service.snooze().unwrap();
        assert_eq!(*fake.withdrawals.lock().unwrap(), 1);
        assert_eq!(service.tick().unwrap(), NudgeDecision::Hold(Hold::Snoozed));
        assert!(service.overview().unwrap().snoozed_until_ms.is_some());
        advance(&fake, HOUR);
        assert_eq!(service.tick().unwrap(), NudgeDecision::Nudge);
        assert_eq!(service.overview().unwrap().snoozed_until_ms, None);
    }

    #[test]
    fn practice_counts_like_a_nudge_for_the_interval() {
        let (service, fake) = service();
        turn_on(&service);
        service.practised().unwrap();
        advance(&fake, HOUR);
        assert_eq!(service.tick().unwrap(), NudgeDecision::Hold(Hold::TooSoon));
    }

    #[test]
    fn turning_nudges_on_asks_macos_for_permission_to_notify() {
        let (service, fake) = service();
        turn_on(&service);
        assert_eq!(*fake.permission_asks.lock().unwrap(), 1);
    }

    #[test]
    fn turning_nudges_off_withdraws_a_shown_nudge() {
        let (service, fake) = service();
        turn_on(&service);
        service.tick().unwrap();
        service.save_settings(CheckInSettings::default()).unwrap();
        assert_eq!(*fake.withdrawals.lock().unwrap(), 1);
    }

    #[test]
    fn invalid_quiet_hours_are_rejected() {
        let (service, _) = service();
        let broken = CheckInSettings {
            quiet_from_minute: 24 * 60,
            ..CheckInSettings::default()
        };
        assert!(matches!(
            service.save_settings(broken),
            Err(CheckInError::InvalidSettings)
        ));
    }

    #[test]
    fn a_sentence_with_the_construction_is_saved_to_memory() {
        let (service, fake) = service();
        let construction = &CONSTRUCTIONS[0];
        let attempt = service
            .try_construction(construction.id, "It turns out the API was fine.")
            .unwrap();
        assert_eq!(
            attempt,
            ConstructionAttempt {
                used: true,
                saved: true
            }
        );
        assert_eq!(
            *fake.remembered.lock().unwrap(),
            vec![(construction.phrase.into(), construction.meaning.into())]
        );
    }

    #[test]
    fn a_sentence_without_it_is_not_saved_and_empty_or_unknown_input_is_rejected() {
        let (service, fake) = service();
        let attempt = service
            .try_construction(CONSTRUCTIONS[0].id, "The API was fine.")
            .unwrap();
        assert_eq!(
            attempt,
            ConstructionAttempt {
                used: false,
                saved: false
            }
        );
        assert!(fake.remembered.lock().unwrap().is_empty());
        assert!(matches!(
            service.try_construction(CONSTRUCTIONS[0].id, "  "),
            Err(CheckInError::EmptyAnswer)
        ));
        assert!(matches!(
            service.try_construction("nope", "It turns out."),
            Err(CheckInError::UnknownConstruction)
        ));
    }

    #[test]
    fn the_overview_carries_settings_todays_construction_and_the_focus() {
        let (service, _) = service();
        let overview = service.overview().unwrap();
        assert!(!overview.settings.nudges);
        assert_eq!(
            overview.construction.id,
            construction_for_day(1_000 / 24).id
        );
        assert_eq!(overview.focus.unwrap().title, "Past simple");
    }

    #[test]
    fn the_widget_is_rewritten_only_when_its_cards_change() {
        let (service, fake) = service();
        assert!(service.refresh_widget().unwrap());
        assert!(!service.refresh_widget().unwrap());
        *fake.due.lock().unwrap() = DueMemory {
            phrases: vec![DuePhrase {
                phrase: "on the fence".into(),
                meaning: "undecided".into(),
            }],
            count: 1,
        };
        assert!(service.refresh_widget().unwrap());
        advance(&fake, 24 * HOUR);
        assert!(service.refresh_widget().unwrap());
        let shows = fake.widget_shows.lock().unwrap();
        assert_eq!(shows.len(), 3);
        assert_eq!(shows[1].due_count, 1);
        assert_ne!(shows[1].cards[0], shows[2].cards[0]);
    }
}
