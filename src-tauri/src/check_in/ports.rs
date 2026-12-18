use super::{
    breakpoints::Signals,
    domain::{CheckInSettings, Moment, NudgeKind, NudgeState},
    error::CheckInError,
    phrase_of_hour::PoolPhrase,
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

pub trait SignalsProbe: Send + Sync {
    fn signals(&self) -> Signals;
}

pub trait Nudger: Send + Sync {
    fn ask_permission(&self);
    fn ask_focus_access(&self) {}
    fn nudge(&self, kind: NudgeKind, body: &str, as_card: bool);
    fn withdraw(&self);
}

pub trait PhraseMemory: Send + Sync {
    fn remember(&self, phrase: &str, meaning: &str) -> Result<(), CheckInError>;
    fn due(&self) -> Result<DueMemory, CheckInError>;
}

pub trait TodayPhrases: Send + Sync {
    fn today(&self) -> Result<Vec<PoolPhrase>, CheckInError>;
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
