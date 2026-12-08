use super::{
    constructions::Construction,
    domain::{CheckInSettings, Moment, NudgeState, Surroundings},
    error::CheckInError,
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
    fn nudge(&self, construction: &Construction);
    fn withdraw(&self);
}

pub trait PhraseMemory: Send + Sync {
    fn remember(&self, phrase: &str, meaning: &str) -> Result<(), CheckInError>;
}

pub trait FocusSource: Send + Sync {
    fn current_focus(&self) -> Result<Option<FocusCard>, CheckInError>;
}
