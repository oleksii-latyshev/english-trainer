use super::{
    domain::{RawSelection, SavedWord, WordCaptureSettings},
    error::WordCaptureError,
};

pub trait SettingsStore: Send + Sync {
    fn load(&self) -> Result<WordCaptureSettings, WordCaptureError>;
    fn save(&self, settings: &WordCaptureSettings) -> Result<(), WordCaptureError>;
}

pub trait SelectionSource: Send + Sync {
    fn supported(&self) -> bool;
    fn access_granted(&self) -> bool;
    fn request_access(&self);
    fn read(&self) -> RawSelection;
}

pub trait Hotkey: Send + Sync {
    fn bind(&self, shortcut: Option<&str>) -> Result<(), WordCaptureError>;
}

pub trait CapturePanel: Send + Sync {
    fn show(&self, capture_id: u32);
}

pub trait PhraseBook: Send + Sync {
    fn save(&self, phrase: &str, meaning: &str) -> Result<SavedWord, WordCaptureError>;
}
