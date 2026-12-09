use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const NUDGE_SHELF_LIFE_MS: i64 = 20 * 60 * 1000;
pub const MINUTES_PER_DAY: u16 = 24 * 60;
const MINUTE_MS: i64 = 60 * 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum NudgeEvery {
    Hour,
    TwoHours,
    ThreeHours,
}

impl NudgeEvery {
    fn interval_ms(self) -> i64 {
        let hours = match self {
            Self::Hour => 1,
            Self::TwoHours => 2,
            Self::ThreeHours => 3,
        };
        hours * 60 * MINUTE_MS
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CheckInSettings {
    pub nudges: bool,
    pub every: NudgeEvery,
    pub quiet_from_minute: u16,
    pub quiet_to_minute: u16,
    pub weekdays_only: bool,
}

impl Default for CheckInSettings {
    fn default() -> Self {
        Self {
            nudges: false,
            every: NudgeEvery::TwoHours,
            quiet_from_minute: 19 * 60,
            quiet_to_minute: 9 * 60,
            weekdays_only: true,
        }
    }
}

impl CheckInSettings {
    pub fn is_valid(&self) -> bool {
        self.quiet_from_minute < MINUTES_PER_DAY && self.quiet_to_minute < MINUTES_PER_DAY
    }

    fn is_quiet_at(&self, minute_of_day: u16) -> bool {
        let (from, to) = (self.quiet_from_minute, self.quiet_to_minute);
        if from == to {
            return false;
        }
        if from < to {
            return (from..to).contains(&minute_of_day);
        }
        minute_of_day >= from || minute_of_day < to
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NudgeKind {
    Construction,
    SelfTalk,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NudgeState {
    pub last_nudge_ms: Option<i64>,
    pub last_practice_ms: Option<i64>,
    pub snoozed_until_ms: Option<i64>,
    #[serde(default)]
    pub last_nudge_kind: Option<NudgeKind>,
}

pub fn next_nudge_kind(state: &NudgeState) -> NudgeKind {
    match state.last_nudge_kind {
        Some(NudgeKind::Construction) => NudgeKind::SelfTalk,
        Some(NudgeKind::SelfTalk) | None => NudgeKind::Construction,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    pub epoch_ms: i64,
    pub local_day: i64,
    pub minute_of_day: u16,
    pub is_weekend: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Surroundings {
    pub full_screen_app_in_front: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hold {
    NudgesOff,
    Weekend,
    QuietHours,
    Snoozed,
    TooSoon,
    FullScreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NudgeDecision {
    Nudge,
    Hold(Hold),
}

pub fn decide_nudge(
    settings: &CheckInSettings,
    state: &NudgeState,
    moment: Moment,
    surroundings: Surroundings,
) -> NudgeDecision {
    let now = moment.epoch_ms;
    let latest = state.last_nudge_ms.max(state.last_practice_ms);
    let hold = if !settings.nudges {
        Some(Hold::NudgesOff)
    } else if settings.weekdays_only && moment.is_weekend {
        Some(Hold::Weekend)
    } else if settings.is_quiet_at(moment.minute_of_day) {
        Some(Hold::QuietHours)
    } else if state.snoozed_until_ms.is_some_and(|until| now < until) {
        Some(Hold::Snoozed)
    } else if latest.is_some_and(|at| now - at < settings.every.interval_ms()) {
        Some(Hold::TooSoon)
    } else if surroundings.full_screen_app_in_front {
        Some(Hold::FullScreen)
    } else {
        None
    };
    hold.map_or(NudgeDecision::Nudge, NudgeDecision::Hold)
}

pub fn nudge_body(kind: NudgeKind, construction_phrase: &str) -> String {
    match kind {
        NudgeKind::Construction => format!(
            "Today's construction is \u{201c}{construction_phrase}\u{201d}. A quick check-in is ready in the menu bar."
        ),
        NudgeKind::SelfTalk => {
            "One minute of self-talk: say what you're doing right now. It's ready in the menu bar."
                .to_string()
        }
    }
}

pub fn nudge_has_expired(state: &NudgeState, now_ms: i64) -> bool {
    state
        .last_nudge_ms
        .is_some_and(|at| now_ms - at >= NUDGE_SHELF_LIFE_MS)
}

pub fn snooze_until(now_ms: i64, minutes: u16) -> i64 {
    now_ms + i64::from(minutes) * MINUTE_MS
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: i64 = 60 * MINUTE_MS;

    fn on() -> CheckInSettings {
        CheckInSettings {
            nudges: true,
            ..CheckInSettings::default()
        }
    }

    fn at(minute_of_day: u16) -> Moment {
        Moment {
            epoch_ms: 100 * HOUR,
            local_day: 4,
            minute_of_day,
            is_weekend: false,
        }
    }

    fn calm() -> Surroundings {
        Surroundings {
            full_screen_app_in_front: false,
        }
    }

    fn decide(settings: &CheckInSettings, state: &NudgeState, moment: Moment) -> NudgeDecision {
        decide_nudge(settings, state, moment, calm())
    }

    #[test]
    fn nudges_are_off_by_default() {
        let settings = CheckInSettings::default();
        assert!(!settings.nudges);
        assert_eq!(
            decide(&settings, &NudgeState::default(), at(14 * 60)),
            NudgeDecision::Hold(Hold::NudgesOff)
        );
    }

    #[test]
    fn a_first_nudge_comes_in_working_hours_when_turned_on() {
        assert_eq!(
            decide(&on(), &NudgeState::default(), at(14 * 60)),
            NudgeDecision::Nudge
        );
    }

    #[test]
    fn quiet_hours_across_midnight_hold_late_evening_night_and_early_morning() {
        for minute in [19 * 60, 23 * 60 + 59, 0, 3 * 60, 9 * 60 - 1] {
            assert_eq!(
                decide(&on(), &NudgeState::default(), at(minute)),
                NudgeDecision::Hold(Hold::QuietHours),
                "minute {minute}"
            );
        }
        for minute in [9 * 60, 12 * 60, 19 * 60 - 1] {
            assert_eq!(
                decide(&on(), &NudgeState::default(), at(minute)),
                NudgeDecision::Nudge,
                "minute {minute}"
            );
        }
    }

    #[test]
    fn quiet_hours_within_one_day_hold_only_that_range() {
        let settings = CheckInSettings {
            quiet_from_minute: 12 * 60,
            quiet_to_minute: 13 * 60,
            ..on()
        };
        assert_eq!(
            decide(&settings, &NudgeState::default(), at(12 * 60 + 30)),
            NudgeDecision::Hold(Hold::QuietHours)
        );
        assert_eq!(
            decide(&settings, &NudgeState::default(), at(13 * 60)),
            NudgeDecision::Nudge
        );
        assert_eq!(
            decide(&settings, &NudgeState::default(), at(22 * 60)),
            NudgeDecision::Nudge
        );
    }

    #[test]
    fn equal_quiet_bounds_mean_no_quiet_hours() {
        let settings = CheckInSettings {
            quiet_from_minute: 0,
            quiet_to_minute: 0,
            ..on()
        };
        assert_eq!(
            decide(&settings, &NudgeState::default(), at(3 * 60)),
            NudgeDecision::Nudge
        );
    }

    #[test]
    fn weekends_are_held_only_when_weekdays_only_is_on() {
        let saturday = Moment {
            is_weekend: true,
            ..at(14 * 60)
        };
        assert_eq!(
            decide(&on(), &NudgeState::default(), saturday),
            NudgeDecision::Hold(Hold::Weekend)
        );
        let every_day = CheckInSettings {
            weekdays_only: false,
            ..on()
        };
        assert_eq!(
            decide(&every_day, &NudgeState::default(), saturday),
            NudgeDecision::Nudge
        );
    }

    #[test]
    fn frequency_counts_from_the_last_nudge_or_the_last_practice() {
        let now = at(14 * 60);
        let settings = on();
        for state in [
            NudgeState {
                last_nudge_ms: Some(now.epoch_ms - HOUR),
                ..NudgeState::default()
            },
            NudgeState {
                last_practice_ms: Some(now.epoch_ms - 2 * HOUR + 1),
                ..NudgeState::default()
            },
        ] {
            assert_eq!(
                decide(&settings, &state, now),
                NudgeDecision::Hold(Hold::TooSoon)
            );
        }
        let later = NudgeState {
            last_nudge_ms: Some(now.epoch_ms - 2 * HOUR),
            last_practice_ms: Some(now.epoch_ms - 3 * HOUR),
            ..NudgeState::default()
        };
        assert_eq!(decide(&settings, &later, now), NudgeDecision::Nudge);
    }

    #[test]
    fn each_frequency_has_its_own_interval() {
        let now = at(14 * 60);
        let state = NudgeState {
            last_nudge_ms: Some(now.epoch_ms - 90 * MINUTE_MS),
            ..NudgeState::default()
        };
        let with = |every| CheckInSettings { every, ..on() };
        assert_eq!(
            decide(&with(NudgeEvery::Hour), &state, now),
            NudgeDecision::Nudge
        );
        assert_eq!(
            decide(&with(NudgeEvery::TwoHours), &state, now),
            NudgeDecision::Hold(Hold::TooSoon)
        );
        assert_eq!(
            decide(&with(NudgeEvery::ThreeHours), &state, now),
            NudgeDecision::Hold(Hold::TooSoon)
        );
    }

    #[test]
    fn a_snooze_holds_until_it_ends() {
        let now = at(14 * 60);
        let snoozed = NudgeState {
            snoozed_until_ms: Some(snooze_until(now.epoch_ms - 30 * MINUTE_MS, 60)),
            ..NudgeState::default()
        };
        assert_eq!(
            decide(&on(), &snoozed, now),
            NudgeDecision::Hold(Hold::Snoozed)
        );
        let over = NudgeState {
            snoozed_until_ms: Some(now.epoch_ms),
            ..NudgeState::default()
        };
        assert_eq!(decide(&on(), &over, now), NudgeDecision::Nudge);
    }

    #[test]
    fn a_full_screen_app_in_front_holds_the_nudge() {
        let busy = Surroundings {
            full_screen_app_in_front: true,
        };
        assert_eq!(
            decide_nudge(&on(), &NudgeState::default(), at(14 * 60), busy),
            NudgeDecision::Hold(Hold::FullScreen)
        );
    }

    #[test]
    fn an_unanswered_nudge_expires_after_its_shelf_life() {
        let state = NudgeState {
            last_nudge_ms: Some(1_000),
            ..NudgeState::default()
        };
        assert!(!nudge_has_expired(&state, 1_000 + NUDGE_SHELF_LIFE_MS - 1));
        assert!(nudge_has_expired(&state, 1_000 + NUDGE_SHELF_LIFE_MS));
        assert!(!nudge_has_expired(&NudgeState::default(), i64::MAX));
    }

    #[test]
    fn nudges_alternate_between_the_construction_and_self_talk() {
        let mut state = NudgeState::default();
        let mut kinds = Vec::new();
        for _ in 0..4 {
            let kind = next_nudge_kind(&state);
            kinds.push(kind);
            state.last_nudge_kind = Some(kind);
        }
        assert_eq!(
            kinds,
            vec![
                NudgeKind::Construction,
                NudgeKind::SelfTalk,
                NudgeKind::Construction,
                NudgeKind::SelfTalk
            ]
        );
    }

    #[test]
    fn each_kind_of_nudge_says_what_is_waiting() {
        assert!(nudge_body(NudgeKind::Construction, "It turns out")
            .contains("\u{201c}It turns out\u{201d}"));
        assert!(nudge_body(NudgeKind::SelfTalk, "It turns out").contains("self-talk"));
    }

    #[test]
    fn a_state_saved_before_self_talk_existed_still_reads() {
        let state: NudgeState = serde_json::from_str(
            r#"{"last_nudge_ms":5,"last_practice_ms":null,"snoozed_until_ms":null}"#,
        )
        .unwrap();
        assert_eq!(state.last_nudge_kind, None);
        assert_eq!(next_nudge_kind(&state), NudgeKind::Construction);
    }

    #[test]
    fn quiet_minutes_past_the_day_are_invalid() {
        assert!(CheckInSettings::default().is_valid());
        let broken = CheckInSettings {
            quiet_to_minute: MINUTES_PER_DAY,
            ..CheckInSettings::default()
        };
        assert!(!broken.is_valid());
    }

    #[test]
    fn settings_cross_ipc_in_snake_case() {
        let json = serde_json::to_value(CheckInSettings::default()).unwrap();
        assert_eq!(json["every"], "two_hours");
        assert_eq!(json["quiet_from_minute"], 19 * 60);
        assert_eq!(json["nudges"], false);
    }
}
