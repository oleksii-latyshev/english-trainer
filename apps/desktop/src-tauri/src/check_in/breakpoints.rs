use super::domain::{CheckInSettings, Moment, NudgeState, PromptOutcome};

const SECOND_MS: i64 = 1000;
const MINUTE_MS: i64 = 60 * SECOND_MS;
pub const SHORTEST_GAP_MS: i64 = 45 * MINUTE_MS;
const LONGEST_GAP_MS: i64 = 3 * 60 * MINUTE_MS;
const SKIPS_THAT_END_THE_DAY: u32 = 3;
const AWAY_BEFORE_RETURN_MS: i64 = 3 * MINUTE_MS;
const CALL_SETTLE_MS: i64 = 30 * SECOND_MS;
const LONG_STAY_MS: i64 = 20 * MINUTE_MS;
const DAY_START_DELAY_MS: i64 = 10 * MINUTE_MS;
const ACTIVE_WITHIN_MS: i64 = MINUTE_MS;
const TYPING_PAUSE_MS: i64 = 5 * SECOND_MS;
const BREAKPOINT_OPEN_MS: i64 = 2 * MINUTE_MS;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Signals {
    pub idle_ms: i64,
    pub since_key_ms: Option<i64>,
    pub microphone_in_use: bool,
    pub front_app: Option<String>,
    pub full_screen: bool,
    pub focus_on: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Breakpoint {
    BackFromIdle,
    CallEnded,
    AppSwitch,
    DayStart,
}

impl Breakpoint {
    pub fn label(self) -> &'static str {
        match self {
            Self::BackFromIdle => "back from idle",
            Self::CallEnded => "call ended",
            Self::AppSwitch => "app switch after a long stay",
            Self::DayStart => "start of the day",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OpenBreakpoint {
    breakpoint: Breakpoint,
    at_ms: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Watch {
    last_seen_ms: Option<i64>,
    last_input_ms: i64,
    microphone_in_use: bool,
    microphone_released_ms: Option<i64>,
    front_app: Option<String>,
    front_since_ms: i64,
    day: Option<i64>,
    day_started_ms: Option<i64>,
    day_start_opened: bool,
    open: Option<OpenBreakpoint>,
}

impl Watch {
    pub fn observe(&self, settings: &CheckInSettings, signals: &Signals, moment: Moment) -> Self {
        let now = moment.epoch_ms;
        let last_input_ms = now - signals.idle_ms;
        let mut next = self.clone();
        let mut opened = None;

        if self.last_seen_ms.is_some()
            && last_input_ms - self.last_input_ms >= AWAY_BEFORE_RETURN_MS
        {
            opened = Some(Breakpoint::BackFromIdle);
        }
        next.last_seen_ms = Some(now);
        next.last_input_ms = last_input_ms;

        if self.microphone_in_use && !signals.microphone_in_use {
            next.microphone_released_ms = Some(now);
        }
        if signals.microphone_in_use {
            next.microphone_released_ms = None;
        }
        next.microphone_in_use = signals.microphone_in_use;
        if next
            .microphone_released_ms
            .is_some_and(|released| now - released >= CALL_SETTLE_MS)
        {
            next.microphone_released_ms = None;
            opened = opened.or(Some(Breakpoint::CallEnded));
        }

        if signals.front_app != self.front_app {
            if self.front_app.is_some() && now - self.front_since_ms >= LONG_STAY_MS {
                opened = opened.or(Some(Breakpoint::AppSwitch));
            }
            next.front_app = signals.front_app.clone();
            next.front_since_ms = now;
        }

        if self.day != Some(moment.local_day) {
            next.day = Some(moment.local_day);
            next.day_started_ms = None;
            next.day_start_opened = false;
        }
        if next.day_started_ms.is_none()
            && signals.idle_ms < ACTIVE_WITHIN_MS
            && !settings.is_quiet_at(moment.minute_of_day)
        {
            next.day_started_ms = Some(now);
        }
        if !next.day_start_opened
            && next
                .day_started_ms
                .is_some_and(|started| now - started >= DAY_START_DELAY_MS)
        {
            next.day_start_opened = true;
            opened = opened.or(Some(Breakpoint::DayStart));
        }

        next.open = opened
            .map(|breakpoint| OpenBreakpoint {
                breakpoint,
                at_ms: now,
            })
            .or(self.open)
            .filter(|open| now - open.at_ms < BREAKPOINT_OPEN_MS);
        next
    }

    pub fn open_breakpoint(&self) -> Option<Breakpoint> {
        self.open.map(|open| open.breakpoint)
    }

    pub fn close_breakpoint(&mut self) {
        self.open = None;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hold {
    NudgesOff,
    Weekend,
    QuietHours,
    DayEnded,
    DailyCap,
    Busy,
    TooSoon,
    NoBreakpoint,
    FullScreen,
    Focus,
    MicrophoneInUse,
    Typing,
}

impl Hold {
    pub fn label(self) -> &'static str {
        match self {
            Self::NudgesOff => "prompts are off",
            Self::Weekend => "weekend",
            Self::QuietHours => "quiet hours",
            Self::DayEnded => "three skipped in a row, done for today",
            Self::DailyCap => "daily cap reached",
            Self::Busy => "busy for an hour",
            Self::TooSoon => "too soon after the last prompt",
            Self::NoBreakpoint => "waiting for a breakpoint",
            Self::FullScreen => "full-screen app in front",
            Self::Focus => "Focus is on",
            Self::MicrophoneInUse => "another app uses the microphone",
            Self::Typing => "typing",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptDecision {
    Show(Breakpoint),
    Hold(Hold),
}

impl PromptDecision {
    pub fn log_line(self, open: Option<Breakpoint>) -> String {
        match (self, open) {
            (Self::Show(breakpoint), _) => format!("Prompt shown: {}.", breakpoint.label()),
            (Self::Hold(hold), Some(breakpoint)) => {
                format!("Prompt held at {}: {}.", breakpoint.label(), hold.label())
            }
            (Self::Hold(hold), None) => format!("Prompt held: {}.", hold.label()),
        }
    }
}

fn skips_in_a_row(state: &NudgeState, local_day: i64) -> u32 {
    let mut skips = 0;
    for prompt in state.prompts.iter().rev() {
        if prompt.local_day != local_day
            || state.last_practice_ms.is_some_and(|at| at >= prompt.at_ms)
        {
            break;
        }
        match prompt.outcome {
            PromptOutcome::Ignored | PromptOutcome::Busy => skips += 1,
            PromptOutcome::Answered => break,
            PromptOutcome::Shown | PromptOutcome::Later => {}
        }
    }
    skips
}

pub fn gap_ms(skips: u32) -> i64 {
    SHORTEST_GAP_MS
        .saturating_mul(1_i64 << skips.min(8))
        .min(LONGEST_GAP_MS)
}

pub fn decide_prompt(
    settings: &CheckInSettings,
    state: &NudgeState,
    signals: &Signals,
    open: Option<Breakpoint>,
    moment: Moment,
) -> PromptDecision {
    let now = moment.epoch_ms;
    let skips = skips_in_a_row(state, moment.local_day);
    let shown_today = state
        .prompts
        .iter()
        .filter(|prompt| prompt.local_day == moment.local_day)
        .count();
    let latest = state.last_nudge_ms.max(state.last_practice_ms);
    let hold = if !settings.nudges {
        Some(Hold::NudgesOff)
    } else if settings.weekdays_only && moment.is_weekend {
        Some(Hold::Weekend)
    } else if settings.is_quiet_at(moment.minute_of_day) {
        Some(Hold::QuietHours)
    } else if skips >= SKIPS_THAT_END_THE_DAY {
        Some(Hold::DayEnded)
    } else if shown_today >= settings.per_day.cap() {
        Some(Hold::DailyCap)
    } else if state.snoozed_until_ms.is_some_and(|until| now < until) {
        Some(Hold::Busy)
    } else if latest.is_some_and(|at| now - at < gap_ms(skips)) {
        Some(Hold::TooSoon)
    } else if open.is_none() {
        Some(Hold::NoBreakpoint)
    } else if signals.full_screen {
        Some(Hold::FullScreen)
    } else if signals.focus_on {
        Some(Hold::Focus)
    } else if signals.microphone_in_use {
        Some(Hold::MicrophoneInUse)
    } else if signals
        .since_key_ms
        .is_some_and(|since| since < TYPING_PAUSE_MS)
    {
        Some(Hold::Typing)
    } else {
        None
    };
    match (hold, open) {
        (Some(hold), _) => PromptDecision::Hold(hold),
        (None, Some(breakpoint)) => PromptDecision::Show(breakpoint),
        (None, None) => PromptDecision::Hold(Hold::NoBreakpoint),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_in::domain::{NudgeKind, PromptsPerDay};

    const HOUR: i64 = 60 * MINUTE_MS;
    const DAY: i64 = 24 * HOUR;
    const START: i64 = 1_000 * DAY + 14 * HOUR;

    fn on() -> CheckInSettings {
        CheckInSettings {
            nudges: true,
            ..CheckInSettings::default()
        }
    }

    fn at(epoch_ms: i64) -> Moment {
        Moment {
            epoch_ms,
            local_day: epoch_ms / DAY,
            minute_of_day: u16::try_from((epoch_ms % DAY) / MINUTE_MS).unwrap(),
            is_weekend: false,
        }
    }

    fn calm() -> Signals {
        Signals {
            idle_ms: 0,
            since_key_ms: Some(HOUR),
            front_app: Some("com.example.editor".into()),
            ..Signals::default()
        }
    }

    fn decide(state: &NudgeState, now: i64) -> PromptDecision {
        decide_prompt(
            &on(),
            state,
            &calm(),
            Some(Breakpoint::BackFromIdle),
            at(now),
        )
    }

    fn shown(state: &mut NudgeState, now: i64, outcome: PromptOutcome) {
        state.record_prompt(at(now), NudgeKind::Construction);
        state.settle_last_prompt(outcome);
    }

    #[test]
    fn a_prompt_is_shown_at_an_open_breakpoint_when_nothing_holds_it() {
        assert_eq!(
            decide(&NudgeState::default(), START),
            PromptDecision::Show(Breakpoint::BackFromIdle)
        );
    }

    #[test]
    fn nothing_is_shown_without_a_breakpoint() {
        assert_eq!(
            decide_prompt(&on(), &NudgeState::default(), &calm(), None, at(START)),
            PromptDecision::Hold(Hold::NoBreakpoint)
        );
    }

    #[test]
    fn settings_hold_prompts_first() {
        let off = CheckInSettings::default();
        let state = NudgeState::default();
        let open = Some(Breakpoint::CallEnded);
        assert_eq!(
            decide_prompt(&off, &state, &calm(), open, at(START)),
            PromptDecision::Hold(Hold::NudgesOff)
        );
        let saturday = Moment {
            is_weekend: true,
            ..at(START)
        };
        assert_eq!(
            decide_prompt(&on(), &state, &calm(), open, saturday),
            PromptDecision::Hold(Hold::Weekend)
        );
        let every_day = CheckInSettings {
            weekdays_only: false,
            ..on()
        };
        assert_eq!(
            decide_prompt(&every_day, &state, &calm(), open, saturday),
            PromptDecision::Show(Breakpoint::CallEnded)
        );
        for minute in [19 * 60, 23 * 60 + 59, 0, 9 * 60 - 1] {
            let night = Moment {
                minute_of_day: minute,
                ..at(START)
            };
            assert_eq!(
                decide_prompt(&on(), &state, &calm(), open, night),
                PromptDecision::Hold(Hold::QuietHours),
                "minute {minute}"
            );
        }
    }

    #[test]
    fn quiet_hours_within_one_day_or_with_equal_bounds() {
        let lunch = CheckInSettings {
            quiet_from_minute: 12 * 60,
            quiet_to_minute: 13 * 60,
            ..on()
        };
        assert!(lunch.is_quiet_at(12 * 60 + 30));
        assert!(!lunch.is_quiet_at(13 * 60));
        assert!(!lunch.is_quiet_at(22 * 60));
        let never = CheckInSettings {
            quiet_from_minute: 0,
            quiet_to_minute: 0,
            ..on()
        };
        assert!(!never.is_quiet_at(3 * 60));
    }

    #[test]
    fn each_signal_holds_an_open_breakpoint() {
        let state = NudgeState::default();
        let open = Some(Breakpoint::AppSwitch);
        let cases = [
            (
                Signals {
                    full_screen: true,
                    ..calm()
                },
                Hold::FullScreen,
            ),
            (
                Signals {
                    focus_on: true,
                    ..calm()
                },
                Hold::Focus,
            ),
            (
                Signals {
                    microphone_in_use: true,
                    ..calm()
                },
                Hold::MicrophoneInUse,
            ),
            (
                Signals {
                    since_key_ms: Some(4 * SECOND_MS),
                    ..calm()
                },
                Hold::Typing,
            ),
        ];
        for (signals, hold) in cases {
            assert_eq!(
                decide_prompt(&on(), &state, &signals, open, at(START)),
                PromptDecision::Hold(hold)
            );
        }
        let paused = Signals {
            since_key_ms: Some(5 * SECOND_MS),
            ..calm()
        };
        assert_eq!(
            decide_prompt(&on(), &state, &paused, open, at(START)),
            PromptDecision::Show(Breakpoint::AppSwitch)
        );
        let unknown_typing = Signals {
            since_key_ms: None,
            ..calm()
        };
        assert_eq!(
            decide_prompt(&on(), &state, &unknown_typing, open, at(START)),
            PromptDecision::Show(Breakpoint::AppSwitch)
        );
    }

    #[test]
    fn prompts_keep_the_gap_from_the_last_prompt_or_practice() {
        let mut state = NudgeState::default();
        shown(&mut state, START, PromptOutcome::Later);
        assert_eq!(
            decide(&state, START + SHORTEST_GAP_MS - 1),
            PromptDecision::Hold(Hold::TooSoon)
        );
        assert_eq!(
            decide(&state, START + SHORTEST_GAP_MS),
            PromptDecision::Show(Breakpoint::BackFromIdle)
        );
        let practised = NudgeState {
            last_practice_ms: Some(START),
            ..NudgeState::default()
        };
        assert_eq!(
            decide(&practised, START + 30 * MINUTE_MS),
            PromptDecision::Hold(Hold::TooSoon)
        );
    }

    #[test]
    fn busy_holds_an_hour() {
        let mut state = NudgeState::default();
        shown(&mut state, START, PromptOutcome::Busy);
        state.snoozed_until_ms = Some(START + HOUR);
        assert_eq!(
            decide(&state, START + HOUR - 1),
            PromptDecision::Hold(Hold::Busy)
        );
        assert_eq!(
            decide(&state, START + HOUR),
            PromptDecision::Hold(Hold::TooSoon)
        );
        assert_eq!(
            decide(&state, START + 90 * MINUTE_MS),
            PromptDecision::Show(Breakpoint::BackFromIdle)
        );
    }

    #[test]
    fn each_skip_doubles_the_gap_up_to_three_hours_and_three_end_the_day() {
        assert_eq!(gap_ms(0), 45 * MINUTE_MS);
        assert_eq!(gap_ms(1), 90 * MINUTE_MS);
        assert_eq!(gap_ms(2), 180 * MINUTE_MS);
        assert_eq!(gap_ms(40), 180 * MINUTE_MS);

        let mut state = NudgeState::default();
        let mut now = START - 5 * HOUR;
        shown(&mut state, now, PromptOutcome::Ignored);
        assert_eq!(
            decide(&state, now + 89 * MINUTE_MS),
            PromptDecision::Hold(Hold::TooSoon)
        );
        now += 90 * MINUTE_MS;
        assert_eq!(
            decide(&state, now),
            PromptDecision::Show(Breakpoint::BackFromIdle)
        );
        shown(&mut state, now, PromptOutcome::Busy);
        assert_eq!(
            decide(&state, now + 179 * MINUTE_MS),
            PromptDecision::Hold(Hold::TooSoon)
        );
        now += 180 * MINUTE_MS;
        assert_eq!(
            decide(&state, now),
            PromptDecision::Show(Breakpoint::BackFromIdle)
        );
        shown(&mut state, now, PromptOutcome::Ignored);
        assert_eq!(
            decide(&state, now + 5 * HOUR),
            PromptDecision::Hold(Hold::DayEnded)
        );
        let tomorrow = now + DAY;
        assert_eq!(
            decide(&state, tomorrow),
            PromptDecision::Show(Breakpoint::BackFromIdle)
        );
    }

    #[test]
    fn later_is_not_a_skip_and_any_answer_resets_the_gap() {
        let mut state = NudgeState::default();
        let mut now = START - 5 * HOUR;
        shown(&mut state, now, PromptOutcome::Ignored);
        now += 90 * MINUTE_MS;
        shown(&mut state, now, PromptOutcome::Later);
        assert_eq!(
            decide(&state, now + 89 * MINUTE_MS),
            PromptDecision::Hold(Hold::TooSoon)
        );
        now += 90 * MINUTE_MS;
        shown(&mut state, now, PromptOutcome::Answered);
        assert_eq!(
            decide(&state, now + SHORTEST_GAP_MS),
            PromptDecision::Show(Breakpoint::BackFromIdle)
        );

        let mut practised = NudgeState::default();
        shown(&mut practised, START - 3 * HOUR, PromptOutcome::Ignored);
        shown(&mut practised, START - 2 * HOUR, PromptOutcome::Ignored);
        practised.last_practice_ms = Some(START - HOUR);
        assert_eq!(
            decide(&practised, START),
            PromptDecision::Show(Breakpoint::BackFromIdle)
        );
    }

    #[test]
    fn the_daily_cap_follows_the_setting() {
        let mut state = NudgeState::default();
        for hour in 0..3 {
            shown(
                &mut state,
                START - 5 * HOUR + hour * HOUR,
                PromptOutcome::Answered,
            );
        }
        let rarely = CheckInSettings {
            per_day: PromptsPerDay::Rarely,
            ..on()
        };
        let open = Some(Breakpoint::DayStart);
        assert_eq!(
            decide_prompt(&rarely, &state, &calm(), open, at(START)),
            PromptDecision::Hold(Hold::DailyCap)
        );
        assert_eq!(
            decide_prompt(&on(), &state, &calm(), open, at(START)),
            PromptDecision::Show(Breakpoint::DayStart)
        );
    }

    fn watch_through(steps: &[(i64, Signals)]) -> Vec<Option<Breakpoint>> {
        let mut watch = Watch::default();
        steps
            .iter()
            .map(|(now, signals)| {
                watch = watch.observe(&on(), signals, at(*now));
                watch.open_breakpoint()
            })
            .collect()
    }

    fn idle(ms: i64) -> Signals {
        Signals {
            idle_ms: ms,
            ..calm()
        }
    }

    #[test]
    fn coming_back_after_three_minutes_away_opens_a_breakpoint() {
        let opened = watch_through(&[
            (START, idle(0)),
            (START + 2 * MINUTE_MS, idle(2 * MINUTE_MS)),
            (START + 3 * MINUTE_MS + 10 * SECOND_MS, idle(5 * SECOND_MS)),
        ]);
        assert_eq!(opened, vec![None, None, Some(Breakpoint::BackFromIdle)]);
        let short = watch_through(&[
            (START, idle(0)),
            (START + 2 * MINUTE_MS + 50 * SECOND_MS, idle(0)),
        ]);
        assert_eq!(short, vec![None, None]);
    }

    #[test]
    fn a_call_ends_thirty_seconds_after_another_app_releases_the_microphone() {
        let call = Signals {
            microphone_in_use: true,
            ..calm()
        };
        let opened = watch_through(&[
            (START, call.clone()),
            (START + 15 * SECOND_MS, calm()),
            (START + 30 * SECOND_MS, calm()),
            (START + 45 * SECOND_MS, calm()),
        ]);
        assert_eq!(opened, vec![None, None, None, Some(Breakpoint::CallEnded)]);
        let resumed = watch_through(&[
            (START, call.clone()),
            (START + 15 * SECOND_MS, calm()),
            (START + 30 * SECOND_MS, call),
            (START + 60 * SECOND_MS, calm()),
        ]);
        assert_eq!(resumed, vec![None, None, None, None]);
    }

    #[test]
    fn switching_apps_after_twenty_minutes_in_one_opens_a_breakpoint() {
        let browser = Signals {
            front_app: Some("com.example.browser".into()),
            ..idle(20 * MINUTE_MS)
        };
        let opened = watch_through(&[
            (START, calm()),
            (START + 20 * MINUTE_MS, browser),
            (START + 25 * MINUTE_MS, idle(25 * MINUTE_MS)),
        ]);
        assert_eq!(opened, vec![None, Some(Breakpoint::AppSwitch), None]);
    }

    #[test]
    fn the_day_starts_ten_minutes_after_the_first_activity_outside_quiet_hours() {
        let nine = 1_000 * DAY + 9 * HOUR;
        let opened = watch_through(&[
            (nine, idle(0)),
            (nine + 10 * MINUTE_MS, idle(10 * MINUTE_MS)),
            (nine + 11 * MINUTE_MS, idle(11 * MINUTE_MS)),
            (nine + 20 * MINUTE_MS, idle(20 * MINUTE_MS)),
        ]);
        assert_eq!(
            opened,
            vec![
                None,
                Some(Breakpoint::DayStart),
                Some(Breakpoint::DayStart),
                None
            ]
        );
        let quiet_morning = watch_through(&[
            (nine - 10 * MINUTE_MS, idle(0)),
            (nine - MINUTE_MS, idle(9 * MINUTE_MS)),
            (nine + 5 * MINUTE_MS, idle(0)),
            (nine + 15 * MINUTE_MS, idle(10 * MINUTE_MS)),
        ]);
        assert_eq!(
            quiet_morning,
            vec![
                None,
                None,
                Some(Breakpoint::BackFromIdle),
                Some(Breakpoint::DayStart)
            ]
        );
    }

    #[test]
    fn a_shown_prompt_closes_its_breakpoint() {
        let mut watch = Watch::default()
            .observe(&on(), &idle(0), at(START))
            .observe(&on(), &idle(5 * SECOND_MS), at(START + 4 * MINUTE_MS));
        assert_eq!(watch.open_breakpoint(), Some(Breakpoint::BackFromIdle));
        watch.close_breakpoint();
        assert_eq!(watch.open_breakpoint(), None);
    }

    #[test]
    fn the_log_line_names_the_reason_and_no_content() {
        assert_eq!(
            PromptDecision::Hold(Hold::Typing).log_line(Some(Breakpoint::CallEnded)),
            "Prompt held at call ended: typing."
        );
        assert_eq!(
            PromptDecision::Show(Breakpoint::DayStart).log_line(Some(Breakpoint::DayStart)),
            "Prompt shown: start of the day."
        );
    }
}
