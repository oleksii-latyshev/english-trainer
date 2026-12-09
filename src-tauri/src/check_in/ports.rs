use super::{
    constructions::Construction,
    domain::{CheckInSettings, Moment, NudgeKind, NudgeState, Surroundings},
    error::CheckInError,
    self_talk::SelfTalkFix,
    widget::{DueMemory, WidgetSnapshot},
    FocusCard,
};

pub trait CheckInStore: Send + Sync {
    fn settings(&self) -> Result<CheckInSettings, CheckInError>;
    fn save_settings(&self, settings: &CheckInSettings) -> Result<(), CheckInError>;
    fn state(&self) -> Result<NudgeState, CheckInError>;
    fn save_state(&self, state: &NudgeState) -> Result<(), CheckInError>;
}

pub trait LocalClock: Send + Sync {
    fn now(&self) -> Result<Moment, CheckInError>;
}

pub trait SurroundingsProbe: Send + Sync {
    fn surroundings(&self) -> Surroundings;
}

pub trait Nudger: Send + Sync {
    fn ask_permission(&self);
    fn nudge(&self, kind: NudgeKind, construction: &Construction);
    fn withdraw(&self);
}

pub trait PhraseMemory: Send + Sync {
    fn remember(&self, phrase: &str, meaning: &str) -> Result<(), CheckInError>;
    fn due(&self) -> Result<DueMemory, CheckInError>;
}

pub trait FocusSource: Send + Sync {
    fn current_focus(&self) -> Result<Option<FocusCard>, CheckInError>;
}

pub trait WidgetShelf: Send + Sync {
    fn show(&self, snapshot: &WidgetSnapshot) -> Result<(), CheckInError>;
}

pub trait SelfTalkCoach: Send + Sync {
    fn find_fixes(
        &self,
        transcript: &str,
        native_language: &str,
    ) -> Result<serde_json::Value, CheckInError>;
}

pub trait ReviewShelf: Send + Sync {
    fn native_language(&self) -> Result<String, CheckInError>;
    fn keep(&self, fixes: &[SelfTalkFix], now_ms: i64) -> Result<(), CheckInError>;
}
