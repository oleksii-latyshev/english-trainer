use super::breakpoints::{decide_prompt, Breakpoint, Hold, PromptDecision, Signals};
use super::domain::{CheckInSettings, Moment, NudgeState};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum PromptStatus {
    On,
    Off,
    Busy { until_ms: i64 },
    Focus,
    QuietHours { until_minute: u16 },
    DoneForToday,
    Weekend,
}

pub fn prompt_status(
    settings: &CheckInSettings,
    state: &NudgeState,
    signals: &Signals,
    moment: Moment,
) -> PromptStatus {
    let decision = decide_prompt(
        settings,
        state,
        signals,
        Some(Breakpoint::BackFromIdle),
        moment,
    );
    match decision {
        PromptDecision::Hold(Hold::NudgesOff) => PromptStatus::Off,
        PromptDecision::Hold(Hold::Weekend) => PromptStatus::Weekend,
        PromptDecision::Hold(Hold::QuietHours) => PromptStatus::QuietHours {
            until_minute: settings.quiet_to_minute,
        },
        PromptDecision::Hold(Hold::DayEnded | Hold::DailyCap) => PromptStatus::DoneForToday,
        PromptDecision::Hold(Hold::Busy) => PromptStatus::Busy {
            until_ms: state.snoozed_until_ms.unwrap_or(moment.epoch_ms),
        },
        _ if signals.focus_on => PromptStatus::Focus,
        _ => PromptStatus::On,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_in::domain::{NudgeKind, PromptOutcome};

    const MINUTE: i64 = 60_000;
    const HOUR: i64 = 60 * MINUTE;
    const DAY: i64 = 24 * HOUR;
    const NOON: i64 = 1_000 * DAY + 12 * HOUR;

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
            minute_of_day: u16::try_from((epoch_ms % DAY) / MINUTE).unwrap(),
            is_weekend: false,
        }
    }

    fn status(settings: &CheckInSettings, state: &NudgeState, signals: &Signals) -> PromptStatus {
        prompt_status(settings, state, signals, at(NOON))
    }

    #[test]
    fn prompts_are_on_when_nothing_holds_them() {
        assert_eq!(
            status(&on(), &NudgeState::default(), &Signals::default()),
            PromptStatus::On
        );
    }

    #[test]
    fn momentary_holds_still_count_as_on() {
        let state = NudgeState {
            last_nudge_ms: Some(NOON - MINUTE),
            ..NudgeState::default()
        };
        let signals = Signals {
            full_screen: true,
            microphone_in_use: true,
            since_key_ms: Some(0),
            ..Signals::default()
        };
        assert_eq!(status(&on(), &state, &signals), PromptStatus::On);
    }

    #[test]
    fn turned_off_prompts_say_off() {
        assert_eq!(
            status(
                &CheckInSettings::default(),
                &NudgeState::default(),
                &Signals::default()
            ),
            PromptStatus::Off
        );
    }

    #[test]
    fn busy_names_when_the_hour_ends() {
        let state = NudgeState {
            snoozed_until_ms: Some(NOON + HOUR),
            ..NudgeState::default()
        };
        assert_eq!(
            status(&on(), &state, &Signals::default()),
            PromptStatus::Busy {
                until_ms: NOON + HOUR
            }
        );
    }

    #[test]
    fn focus_is_named_instead_of_on() {
        let signals = Signals {
            focus_on: true,
            ..Signals::default()
        };
        assert_eq!(
            status(&on(), &NudgeState::default(), &signals),
            PromptStatus::Focus
        );
    }

    #[test]
    fn quiet_hours_name_when_they_end() {
        let settings = CheckInSettings {
            quiet_from_minute: 11 * 60,
            quiet_to_minute: 13 * 60,
            ..on()
        };
        assert_eq!(
            status(&settings, &NudgeState::default(), &Signals::default()),
            PromptStatus::QuietHours { until_minute: 780 }
        );
    }

    #[test]
    fn the_weekend_holds_prompts_when_weekdays_only() {
        let moment = Moment {
            is_weekend: true,
            ..at(NOON)
        };
        assert_eq!(
            prompt_status(&on(), &NudgeState::default(), &Signals::default(), moment),
            PromptStatus::Weekend
        );
    }

    #[test]
    fn three_skips_in_a_row_end_the_day() {
        let mut state = NudgeState::default();
        for step in 0..3 {
            state.record_prompt(at(NOON - (4 - step) * HOUR), NudgeKind::SelfTalk);
            state.settle_last_prompt(PromptOutcome::Ignored);
        }
        assert_eq!(
            status(&on(), &state, &Signals::default()),
            PromptStatus::DoneForToday
        );
    }

    #[test]
    fn the_status_crosses_ipc_with_a_kind_tag() {
        let json = serde_json::to_value(PromptStatus::Busy { until_ms: 5 }).unwrap();
        assert_eq!(json["kind"], "busy");
        assert_eq!(json["until_ms"], 5);
    }
}
