use super::{
    breakpoints::{decide_prompt, Breakpoint, PromptDecision, Signals, Watch},
    constructions::{construction_for_day, find_construction, uses_construction, ConstructionCard},
    domain::{
        next_nudge_kind, nudge_body, nudge_has_expired, snooze_until, CheckInSettings, Moment,
        NudgeKind, NudgeState, PromptOutcome, NUDGE_SHELF_LIFE_MS,
    },
    error::CheckInError,
    phrase_of_hour::{hour_of, phrase_for_hour, HourPhrase, HourPools, PoolPhrase},
    ports::{
        CheckInStore, FocusSource, LocalClock, Nudger, PhraseMemory, ReviewShelf, SelfTalkCoach,
        SignalsProbe, TodayPhrases, WidgetShelf,
    },
    questions::{app_kind, self_talk_question},
    self_talk::{spoken_part, validate_fixes, SelfTalkResult},
    status::{prompt_status, PromptStatus},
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
    pub phrase_of_hour: HourPhrase,
    pub focus: Option<FocusCard>,
    pub snoozed_until_ms: Option<i64>,
    pub prompt_status: PromptStatus,
    pub self_talk_question: Option<String>,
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
    pub signals: Arc<dyn SignalsProbe>,
    pub nudger: Arc<dyn Nudger>,
    pub memory: Arc<dyn PhraseMemory>,
    pub today: Arc<dyn TodayPhrases>,
    pub focus: Arc<dyn FocusSource>,
    pub widget: Arc<dyn WidgetShelf>,
    pub coach: Arc<dyn SelfTalkCoach>,
    pub review: Arc<dyn ReviewShelf>,
}

#[derive(Debug, Clone, Copy)]
struct AskedQuestion {
    at_ms: i64,
    text: &'static str,
}

#[derive(Default)]
struct Watching {
    watch: Watch,
    last_line: String,
    question: Option<AskedQuestion>,
}

#[derive(Clone)]
pub struct CheckInService {
    ports: Arc<CheckInPorts>,
    state_lock: Arc<Mutex<()>>,
    watch: Arc<Mutex<Watching>>,
    shown_on_widget: Arc<Mutex<Option<WidgetSnapshot>>>,
}

impl CheckInService {
    pub fn new(ports: CheckInPorts) -> Self {
        Self {
            ports: Arc::new(ports),
            state_lock: Arc::new(Mutex::new(())),
            watch: Arc::new(Mutex::new(Watching::default())),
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
                if settings.card {
                    ports.nudger.ask_focus_access();
                } else {
                    ports.nudger.ask_permission();
                }
            } else {
                ports.nudger.withdraw();
            }
            Ok(settings)
        })
    }

    fn hour_pools(&self) -> Result<HourPools, CheckInError> {
        let due = self
            .ports
            .memory
            .due()?
            .phrases
            .into_iter()
            .map(|phrase| PoolPhrase {
                needles: vec![phrase.phrase.clone()],
                text: phrase.phrase,
                meaning: phrase.meaning,
                when: None,
                example: None,
            })
            .collect();
        Ok(HourPools {
            today: self.ports.today.today()?,
            due,
        })
    }

    fn watching(&self) -> Result<std::sync::MutexGuard<'_, Watching>, CheckInError> {
        self.watch
            .lock()
            .map_err(|_| CheckInError::storage("lock")(std::io::Error::other("poisoned")))
    }

    fn forget_question(&self) -> Result<(), CheckInError> {
        self.watching()?.question = None;
        Ok(())
    }

    pub fn overview(&self) -> Result<CheckInOverview, CheckInError> {
        let moment = self.ports.clock.now()?;
        let state = self.ports.store.state()?;
        let settings = self.ports.store.settings()?;
        let status = prompt_status(&settings, &state, &self.ports.signals.signals(), moment);
        let self_talk_question = self
            .watching()?
            .question
            .filter(|asked| moment.epoch_ms - asked.at_ms < NUDGE_SHELF_LIFE_MS)
            .map(|asked| asked.text.to_string());
        Ok(CheckInOverview {
            settings,
            construction: construction_for_day(moment.local_day).into(),
            phrase_of_hour: phrase_for_hour(
                &self.hour_pools()?,
                moment.local_day,
                hour_of(&moment),
            ),
            focus: self.ports.focus.current_focus()?,
            snoozed_until_ms: state
                .snoozed_until_ms
                .filter(|until| *until > moment.epoch_ms),
            self_talk_question,
            prompt_status: status,
        })
    }

    pub fn resume(&self) -> Result<(), CheckInError> {
        self.locked(|ports| {
            let mut state = ports.store.state()?;
            if state.snoozed_until_ms.take().is_some() {
                ports.store.save_state(&state)?;
            }
            Ok(())
        })
    }

    pub fn snooze(&self) -> Result<(), CheckInError> {
        self.locked(|ports| {
            let now = ports.clock.now()?.epoch_ms;
            let mut state = ports.store.state()?;
            state.snoozed_until_ms = Some(snooze_until(now, SNOOZE_MINUTES));
            state.settle_last_prompt(PromptOutcome::Busy);
            ports.store.save_state(&state)?;
            ports.nudger.withdraw();
            Ok(())
        })?;
        self.forget_question()
    }

    pub fn practised(&self) -> Result<(), CheckInError> {
        self.locked(|ports| {
            let now = ports.clock.now()?.epoch_ms;
            let mut state = ports.store.state()?;
            state.last_practice_ms = Some(now);
            state.settle_last_prompt(PromptOutcome::Answered);
            ports.store.save_state(&state)?;
            ports.nudger.withdraw();
            Ok(())
        })?;
        self.forget_question()
    }

    pub fn put_off(&self) -> Result<(), CheckInError> {
        self.settle(PromptOutcome::Later)
    }

    pub fn ignore(&self) -> Result<(), CheckInError> {
        self.locked(|ports| {
            let mut state = ports.store.state()?;
            if state.settle_last_prompt(PromptOutcome::Ignored) {
                ports.store.save_state(&state)?;
            }
            ports.nudger.withdraw();
            Ok(())
        })
    }

    fn settle(&self, outcome: PromptOutcome) -> Result<(), CheckInError> {
        self.locked(|ports| {
            let mut state = ports.store.state()?;
            if state.settle_last_prompt(outcome) {
                ports.store.save_state(&state)?;
            }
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
        let snapshot = widget_snapshot(&self.hour_pools()?, &moment);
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

    pub fn tick(&self) -> Result<PromptDecision, CheckInError> {
        let signals = self.ports.signals.signals();
        self.locked(|ports| {
            let moment = ports.clock.now()?;
            let settings = ports.store.settings()?;
            let mut state = ports.store.state()?;
            if nudge_has_expired(&state, moment.epoch_ms) {
                ports.nudger.withdraw();
                if state.settle_last_prompt(PromptOutcome::Ignored) {
                    ports.store.save_state(&state)?;
                }
            }
            let mut watching = self.watching()?;
            watching.watch = watching.watch.observe(&settings, &signals, moment);
            let open = watching.watch.open_breakpoint();
            let decision = decide_prompt(&settings, &state, &signals, open, moment);
            if let PromptDecision::Show(breakpoint) = decision {
                let shown = Shown {
                    moment,
                    breakpoint,
                    settings: &settings,
                    signals: &signals,
                };
                watching.question =
                    show_prompt(ports, &mut state, shown)?.map(|text| AskedQuestion {
                        at_ms: moment.epoch_ms,
                        text,
                    });
                watching.watch.close_breakpoint();
            }
            let line = decision.log_line(open);
            if line != watching.last_line {
                crate::diagnostics::log("check-in", format_args!("{line}"));
                watching.last_line = line;
            }
            Ok(decision)
        })
    }
}

struct Shown<'a> {
    moment: Moment,
    breakpoint: Breakpoint,
    settings: &'a CheckInSettings,
    signals: &'a Signals,
}

fn question_for(state: &NudgeState, shown: &Shown) -> &'static str {
    let kind = shown
        .signals
        .front_app
        .as_deref()
        .filter(|_| shown.settings.app_kind_questions)
        .map(app_kind);
    let turn = state
        .prompts
        .iter()
        .filter(|prompt| {
            prompt.local_day == shown.moment.local_day && prompt.kind == NudgeKind::SelfTalk
        })
        .count();
    self_talk_question(shown.breakpoint, kind, turn)
}

fn show_prompt(
    ports: &CheckInPorts,
    state: &mut NudgeState,
    shown: Shown,
) -> Result<Option<&'static str>, CheckInError> {
    let kind = next_nudge_kind(state);
    let question = (kind == NudgeKind::SelfTalk).then(|| question_for(state, &shown));
    ports.nudger.nudge(
        kind,
        &nudge_body(kind, question.unwrap_or_default()),
        shown.settings.card,
    );
    state.record_prompt(shown.moment, kind);
    ports.store.save_state(state)?;
    Ok(question)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_in::breakpoints::{Breakpoint, Hold, Signals};
    use crate::check_in::constructions::CONSTRUCTIONS;
    use crate::check_in::domain::{NudgeKind, NUDGE_SHELF_LIFE_MS};
    use crate::check_in::phrase_of_hour::HourSource;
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
        front_app: Mutex<Option<String>>,
        nudges: Mutex<Vec<(NudgeKind, String, bool)>>,
        focus_asks: Mutex<u32>,
        permission_asks: Mutex<u32>,
        withdrawals: Mutex<u32>,
        remembered: Mutex<Vec<(String, String)>>,
        due: Mutex<DueMemory>,
        today_phrases: Mutex<Vec<PoolPhrase>>,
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
            Ok(self.state.lock().unwrap().clone())
        }
        fn save_state(&self, state: &NudgeState) -> Result<(), CheckInError> {
            *self.state.lock().unwrap() = state.clone();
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

    impl SignalsProbe for Fake {
        fn signals(&self) -> Signals {
            Signals {
                full_screen: *self.full_screen.lock().unwrap(),
                front_app: self.front_app.lock().unwrap().clone(),
                ..Signals::default()
            }
        }
    }

    impl Nudger for Fake {
        fn ask_permission(&self) {
            *self.permission_asks.lock().unwrap() += 1;
        }
        fn ask_focus_access(&self) {
            *self.focus_asks.lock().unwrap() += 1;
        }
        fn nudge(&self, kind: NudgeKind, body: &str, as_card: bool) {
            self.nudges
                .lock()
                .unwrap()
                .push((kind, body.into(), as_card));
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

    impl TodayPhrases for Fake {
        fn today(&self) -> Result<Vec<PoolPhrase>, CheckInError> {
            Ok(self.today_phrases.lock().unwrap().clone())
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
            signals: fake.clone(),
            nudger: fake.clone(),
            memory: fake.clone(),
            today: fake.clone(),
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
            PromptDecision::Hold(Hold::NudgesOff)
        );
        assert!(fake.nudges.lock().unwrap().is_empty());
    }

    fn come_back(service: &CheckInService, fake: &Fake) -> PromptDecision {
        advance(fake, 5 * MINUTE);
        service.tick().unwrap()
    }

    const MINUTE: i64 = 60 * 1000;
    const SHOWN: PromptDecision = PromptDecision::Show(Breakpoint::BackFromIdle);

    fn outcomes(fake: &Fake) -> Vec<PromptOutcome> {
        fake.state
            .lock()
            .unwrap()
            .prompts
            .iter()
            .map(|prompt| prompt.outcome)
            .collect()
    }

    #[test]
    fn prompts_come_only_at_breakpoints_keep_the_gap_and_alternate_kinds() {
        let (service, fake) = service();
        turn_on(&service);
        assert_eq!(
            service.tick().unwrap(),
            PromptDecision::Hold(Hold::NoBreakpoint)
        );
        assert_eq!(come_back(&service, &fake), SHOWN);
        service.practised().unwrap();
        advance(&fake, 30 * MINUTE);
        assert_eq!(service.tick().unwrap(), PromptDecision::Hold(Hold::TooSoon));
        assert_eq!(
            come_back(&service, &fake),
            PromptDecision::Hold(Hold::TooSoon)
        );
        advance(&fake, 10 * MINUTE);
        assert_eq!(service.tick().unwrap(), SHOWN);
        assert_eq!(
            *fake.nudges.lock().unwrap(),
            vec![
                (
                    NudgeKind::Construction,
                    nudge_body(NudgeKind::Construction, ""),
                    false
                ),
                (
                    NudgeKind::SelfTalk,
                    nudge_body(
                        NudgeKind::SelfTalk,
                        "Welcome back — what were you doing before the break, and what's next?"
                    ),
                    false
                ),
            ]
        );
        assert_eq!(
            outcomes(&fake),
            vec![PromptOutcome::Answered, PromptOutcome::Shown]
        );
    }

    fn self_talk_prompt(service: &CheckInService, fake: &Fake) -> String {
        service.tick().unwrap();
        assert_eq!(come_back(service, fake), SHOWN);
        service.practised().unwrap();
        advance(fake, 45 * MINUTE);
        assert_eq!(come_back(service, fake), SHOWN);
        fake.nudges.lock().unwrap().last().cloned().unwrap().1
    }

    #[test]
    fn the_breakpoint_chooses_the_self_talk_question_while_the_app_switch_is_off() {
        let (service, fake) = service();
        turn_on(&service);
        *fake.front_app.lock().unwrap() = Some("com.microsoft.VSCode".into());
        let body = self_talk_prompt(&service, &fake);
        assert!(body.starts_with("Welcome back — "));
        assert_eq!(
            service.overview().unwrap().self_talk_question.as_deref(),
            Some("Welcome back — what were you doing before the break, and what's next?")
        );
    }

    #[test]
    fn the_app_kind_chooses_the_question_when_switched_on_and_nothing_names_the_app() {
        let (service, fake) = service();
        service
            .save_settings(CheckInSettings {
                nudges: true,
                app_kind_questions: true,
                ..CheckInSettings::default()
            })
            .unwrap();
        let bundle_id = "com.microsoft.VSCode";
        *fake.front_app.lock().unwrap() = Some(bundle_id.into());
        let body = self_talk_prompt(&service, &fake);
        assert_eq!(
            body,
            "You're in the editor — what are you fixing and why? One minute of self-talk is ready in the menu bar."
        );
        let overview = service.overview().unwrap();
        assert_eq!(
            overview.self_talk_question.as_deref(),
            Some("You're in the editor — what are you fixing and why?")
        );
        let stored = format!(
            "{}{}{:?}",
            serde_json::to_string(&*fake.state.lock().unwrap()).unwrap(),
            serde_json::to_string(&*fake.settings.lock().unwrap()).unwrap(),
            service.watch.lock().unwrap().last_line,
        )
        .to_lowercase();
        for named in [
            bundle_id.to_lowercase().as_str(),
            "vscode",
            "visual studio",
            "editor",
        ] {
            assert!(!stored.contains(named), "{named} leaked into {stored}");
        }
        assert!(!body.to_lowercase().contains("vscode"));
    }

    #[test]
    fn the_question_is_forgotten_once_answered_or_stale() {
        let (answered, fake) = service();
        turn_on(&answered);
        self_talk_prompt(&answered, &fake);
        answered.practised().unwrap();
        assert_eq!(answered.overview().unwrap().self_talk_question, None);

        let (stale, fake) = service();
        turn_on(&stale);
        self_talk_prompt(&stale, &fake);
        advance(&fake, NUDGE_SHELF_LIFE_MS);
        assert_eq!(stale.overview().unwrap().self_talk_question, None);
    }

    #[test]
    fn a_construction_prompt_asks_no_question() {
        let (service, fake) = service();
        turn_on(&service);
        service.tick().unwrap();
        come_back(&service, &fake);
        assert_eq!(service.overview().unwrap().self_talk_question, None);
    }

    #[test]
    fn a_held_breakpoint_stays_open_until_full_screen_ends() {
        let (service, fake) = service();
        turn_on(&service);
        service.tick().unwrap();
        *fake.full_screen.lock().unwrap() = true;
        assert_eq!(
            come_back(&service, &fake),
            PromptDecision::Hold(Hold::FullScreen)
        );
        *fake.full_screen.lock().unwrap() = false;
        advance(&fake, MINUTE);
        assert_eq!(service.tick().unwrap(), SHOWN);
    }

    #[test]
    fn closing_the_panel_puts_a_shown_prompt_off_until_the_next_breakpoint() {
        let (service, fake) = service();
        turn_on(&service);
        service.tick().unwrap();
        come_back(&service, &fake);
        service.put_off().unwrap();
        assert_eq!(outcomes(&fake), vec![PromptOutcome::Later]);
        advance(&fake, 45 * MINUTE);
        assert_eq!(come_back(&service, &fake), SHOWN);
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
        assert_eq!(service.tick().unwrap(), PromptDecision::Hold(Hold::TooSoon));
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
    fn an_untouched_prompt_is_withdrawn_counted_as_ignored_and_doubles_the_gap() {
        let (service, fake) = service();
        turn_on(&service);
        service.tick().unwrap();
        come_back(&service, &fake);
        let before = *fake.withdrawals.lock().unwrap();
        advance(&fake, NUDGE_SHELF_LIFE_MS);
        service.tick().unwrap();
        assert_eq!(*fake.withdrawals.lock().unwrap(), before + 1);
        assert_eq!(outcomes(&fake), vec![PromptOutcome::Ignored]);
        advance(&fake, 60 * MINUTE);
        assert_eq!(
            come_back(&service, &fake),
            PromptDecision::Hold(Hold::TooSoon)
        );
        advance(&fake, 10 * MINUTE);
        assert_eq!(service.tick().unwrap(), SHOWN);
    }

    #[test]
    fn busy_withdraws_the_prompt_and_holds_for_an_hour() {
        let (service, fake) = service();
        turn_on(&service);
        service.tick().unwrap();
        come_back(&service, &fake);
        service.snooze().unwrap();
        assert_eq!(*fake.withdrawals.lock().unwrap(), 1);
        assert_eq!(outcomes(&fake), vec![PromptOutcome::Busy]);
        assert_eq!(come_back(&service, &fake), PromptDecision::Hold(Hold::Busy));
        assert!(service.overview().unwrap().snoozed_until_ms.is_some());
        advance(&fake, HOUR);
        assert_eq!(service.overview().unwrap().snoozed_until_ms, None);
        assert_eq!(
            come_back(&service, &fake),
            PromptDecision::Hold(Hold::TooSoon)
        );
        advance(&fake, 20 * MINUTE);
        assert_eq!(service.tick().unwrap(), SHOWN);
    }

    #[test]
    fn resume_ends_the_busy_hour_and_the_status_follows() {
        let (service, _) = service();
        turn_on(&service);
        assert_eq!(service.overview().unwrap().prompt_status, PromptStatus::On);
        service.snooze().unwrap();
        assert!(matches!(
            service.overview().unwrap().prompt_status,
            PromptStatus::Busy { .. }
        ));
        service.resume().unwrap();
        let overview = service.overview().unwrap();
        assert_eq!(overview.snoozed_until_ms, None);
        assert_eq!(overview.prompt_status, PromptStatus::On);
    }

    #[test]
    fn practice_counts_like_a_prompt_for_the_gap() {
        let (service, fake) = service();
        turn_on(&service);
        service.tick().unwrap();
        service.practised().unwrap();
        advance(&fake, 30 * MINUTE);
        assert_eq!(service.tick().unwrap(), PromptDecision::Hold(Hold::TooSoon));
    }

    #[test]
    fn turning_nudges_on_asks_macos_for_permission_to_notify() {
        let (service, fake) = service();
        turn_on(&service);
        assert_eq!(*fake.permission_asks.lock().unwrap(), 1);
    }

    #[test]
    fn the_card_setting_shows_the_prompt_as_a_card_and_asks_only_for_focus_access() {
        let (service, fake) = service();
        service
            .save_settings(CheckInSettings {
                nudges: true,
                card: true,
                ..CheckInSettings::default()
            })
            .unwrap();
        assert_eq!(*fake.focus_asks.lock().unwrap(), 1);
        assert_eq!(*fake.permission_asks.lock().unwrap(), 0);
        service.tick().unwrap();
        come_back(&service, &fake);
        assert_eq!(
            *fake.nudges.lock().unwrap(),
            vec![(
                NudgeKind::Construction,
                nudge_body(NudgeKind::Construction, ""),
                true
            )]
        );
    }

    #[test]
    fn nothing_asks_for_focus_access_while_the_card_is_off() {
        let (service, fake) = service();
        turn_on(&service);
        assert_eq!(*fake.focus_asks.lock().unwrap(), 0);
    }

    #[test]
    fn ignoring_a_shown_prompt_settles_it_ignored_and_withdraws_it() {
        let (service, fake) = service();
        turn_on(&service);
        service.tick().unwrap();
        come_back(&service, &fake);
        let before = *fake.withdrawals.lock().unwrap();
        service.ignore().unwrap();
        assert_eq!(outcomes(&fake), vec![PromptOutcome::Ignored]);
        assert_eq!(*fake.withdrawals.lock().unwrap(), before + 1);
    }

    #[test]
    fn ignoring_never_overwrites_an_answered_prompt() {
        let (service, fake) = service();
        turn_on(&service);
        service.tick().unwrap();
        come_back(&service, &fake);
        service.practised().unwrap();
        service.ignore().unwrap();
        assert_eq!(outcomes(&fake), vec![PromptOutcome::Answered]);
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
    fn the_overview_carries_the_phrase_of_the_hour_from_the_best_pool() {
        let (service, fake) = service();
        assert_eq!(
            service.overview().unwrap().phrase_of_hour.source,
            HourSource::Construction
        );
        *fake.today_phrases.lock().unwrap() = vec![PoolPhrase {
            text: "on the fence".into(),
            needles: vec!["on the fence".into()],
            meaning: "undecided".into(),
            when: None,
            example: Some("I'm on the fence.".into()),
        }];
        let hour = service.overview().unwrap().phrase_of_hour;
        assert_eq!(hour.source, HourSource::Today);
        assert_eq!(hour.hour, 14);
        assert_eq!(hour.example.unwrap().mark, "on the fence");
    }

    #[test]
    fn the_widget_is_rewritten_only_when_its_phrases_change() {
        let (service, fake) = service();
        assert!(service.refresh_widget().unwrap());
        assert!(!service.refresh_widget().unwrap());
        *fake.due.lock().unwrap() = DueMemory {
            phrases: vec![DuePhrase {
                phrase: "on the fence".into(),
                meaning: "undecided".into(),
            }],
        };
        assert!(service.refresh_widget().unwrap());
        advance(&fake, HOUR);
        assert!(service.refresh_widget().unwrap());
        let shows = fake.widget_shows.lock().unwrap();
        assert_eq!(shows.len(), 3);
        assert_eq!(shows[1].entries[0].phrase.phrase, "on the fence");
        assert_ne!(shows[1].entries[0], shows[2].entries[0]);
    }
}
