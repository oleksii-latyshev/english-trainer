use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const NUDGE_SHELF_LIFE_MS: i64 = 20 * 60 * 1000;
pub const MINUTES_PER_DAY: u16 = 24 * 60;
const MINUTE_MS: i64 = 60 * 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PromptsPerDay {
    Rarely,
    #[default]
    Sometimes,
    Often,
}

impl PromptsPerDay {
    pub fn cap(self) -> usize {
        match self {
            Self::Rarely => 3,
            Self::Sometimes => 6,
            Self::Often => 10,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CheckInSettings {
    pub nudges: bool,
    #[serde(default)]
    pub per_day: PromptsPerDay,
    pub quiet_from_minute: u16,
    pub quiet_to_minute: u16,
    pub weekdays_only: bool,
    #[serde(default)]
    pub app_kind_questions: bool,
    #[serde(default)]
    pub card: bool,
}

impl Default for CheckInSettings {
    fn default() -> Self {
        Self {
            nudges: false,
            per_day: PromptsPerDay::Sometimes,
            quiet_from_minute: 19 * 60,
            quiet_to_minute: 9 * 60,
            weekdays_only: true,
            app_kind_questions: false,
            card: false,
        }
    }
}

impl CheckInSettings {
    pub fn is_valid(&self) -> bool {
        self.quiet_from_minute < MINUTES_PER_DAY && self.quiet_to_minute < MINUTES_PER_DAY
    }

    pub fn is_quiet_at(&self, minute_of_day: u16) -> bool {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromptOutcome {
    Shown,
    Answered,
    Later,
    Busy,
    Ignored,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptRecord {
    pub at_ms: i64,
    pub local_day: i64,
    pub kind: NudgeKind,
    pub outcome: PromptOutcome,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NudgeState {
    pub last_nudge_ms: Option<i64>,
    pub last_practice_ms: Option<i64>,
    pub snoozed_until_ms: Option<i64>,
    #[serde(default)]
    pub last_nudge_kind: Option<NudgeKind>,
    #[serde(default)]
    pub prompts: Vec<PromptRecord>,
}

impl NudgeState {
    pub fn record_prompt(&mut self, at: Moment, kind: NudgeKind) {
        self.last_nudge_ms = Some(at.epoch_ms);
        self.last_nudge_kind = Some(kind);
        self.prompts
            .retain(|prompt| prompt.local_day == at.local_day);
        self.prompts.push(PromptRecord {
            at_ms: at.epoch_ms,
            local_day: at.local_day,
            kind,
            outcome: PromptOutcome::Shown,
        });
    }

    pub fn settle_last_prompt(&mut self, outcome: PromptOutcome) -> bool {
        let Some(last) = self.prompts.last_mut() else {
            return false;
        };
        let open = match outcome {
            PromptOutcome::Answered | PromptOutcome::Busy => {
                matches!(last.outcome, PromptOutcome::Shown | PromptOutcome::Later)
            }
            PromptOutcome::Later | PromptOutcome::Ignored => last.outcome == PromptOutcome::Shown,
            PromptOutcome::Shown => false,
        };
        if open {
            last.outcome = outcome;
        }
        open
    }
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

pub fn nudge_body(kind: NudgeKind, question: &str) -> String {
    match kind {
        NudgeKind::Construction => {
            "A sentence to say in English is ready in the menu bar.".to_string()
        }
        NudgeKind::SelfTalk => {
            format!("{question} One minute of self-talk is ready in the menu bar.")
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

    fn moment(epoch_ms: i64, local_day: i64) -> Moment {
        Moment {
            epoch_ms,
            local_day,
            minute_of_day: 14 * 60,
            is_weekend: false,
        }
    }

    #[test]
    fn the_daily_cap_follows_how_often() {
        assert_eq!(PromptsPerDay::Rarely.cap(), 3);
        assert_eq!(PromptsPerDay::Sometimes.cap(), 6);
        assert_eq!(PromptsPerDay::Often.cap(), 10);
        assert_eq!(CheckInSettings::default().per_day, PromptsPerDay::Sometimes);
    }

    #[test]
    fn a_prompt_is_recorded_without_content_and_only_today_is_kept() {
        let mut state = NudgeState::default();
        state.record_prompt(moment(10, 1), NudgeKind::Construction);
        state.record_prompt(moment(20, 2), NudgeKind::SelfTalk);
        assert_eq!(
            state.prompts,
            vec![PromptRecord {
                at_ms: 20,
                local_day: 2,
                kind: NudgeKind::SelfTalk,
                outcome: PromptOutcome::Shown,
            }]
        );
        assert_eq!(state.last_nudge_ms, Some(20));
        assert_eq!(state.last_nudge_kind, Some(NudgeKind::SelfTalk));
    }

    #[test]
    fn an_outcome_settles_only_a_prompt_still_open_for_it() {
        let mut state = NudgeState::default();
        assert!(!state.settle_last_prompt(PromptOutcome::Answered));
        state.record_prompt(moment(10, 1), NudgeKind::Construction);
        assert!(state.settle_last_prompt(PromptOutcome::Later));
        assert!(!state.settle_last_prompt(PromptOutcome::Ignored));
        assert!(state.settle_last_prompt(PromptOutcome::Answered));
        assert!(!state.settle_last_prompt(PromptOutcome::Busy));
        assert_eq!(state.prompts[0].outcome, PromptOutcome::Answered);
    }

    #[test]
    fn settings_saved_with_the_old_interval_still_read() {
        let settings: CheckInSettings = serde_json::from_str(
            r#"{"nudges":true,"every":"hour","quiet_from_minute":1140,"quiet_to_minute":540,"weekdays_only":true}"#,
        )
        .unwrap();
        assert_eq!(settings.per_day, PromptsPerDay::Sometimes);
        assert!(settings.nudges);
        assert!(!settings.app_kind_questions);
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
        assert!(nudge_body(NudgeKind::Construction, "Why?").contains("sentence to say in English"));
        assert_eq!(
            nudge_body(NudgeKind::SelfTalk, "Back from a call — what was decided?"),
            "Back from a call — what was decided? One minute of self-talk is ready in the menu bar."
        );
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
        assert_eq!(json["per_day"], "sometimes");
        assert_eq!(json["quiet_from_minute"], 19 * 60);
        assert_eq!(json["nudges"], false);
        assert_eq!(json["app_kind_questions"], false);
        assert_eq!(json["card"], false);
    }

    #[test]
    fn settings_saved_before_the_card_existed_still_read_with_the_card_off() {
        let settings: CheckInSettings = serde_json::from_str(
            r#"{"nudges":true,"per_day":"often","quiet_from_minute":1140,"quiet_to_minute":540,"weekdays_only":true}"#,
        )
        .unwrap();
        assert!(settings.nudges);
        assert!(!settings.card);
    }
}
