use super::{
    domain::{
        capture, normalize_shortcut, SavedWord, WordCapture, WordCaptureOverview,
        WordCaptureSettings,
    },
    error::WordCaptureError,
    ports::{CapturePanel, Hotkey, PhraseBook, SelectionSource, SettingsStore},
};
use std::sync::{Arc, Mutex};

pub struct WordCapturePorts {
    pub store: Arc<dyn SettingsStore>,
    pub selection: Arc<dyn SelectionSource>,
    pub hotkey: Arc<dyn Hotkey>,
    pub panel: Arc<dyn CapturePanel>,
    pub phrases: Arc<dyn PhraseBook>,
}

#[derive(Clone)]
pub struct WordCaptureService {
    ports: Arc<WordCapturePorts>,
    latest: Arc<Mutex<Option<WordCapture>>>,
}

impl WordCaptureService {
    pub fn new(ports: WordCapturePorts) -> Self {
        Self {
            ports: Arc::new(ports),
            latest: Arc::new(Mutex::new(None)),
        }
    }

    pub fn start(&self) -> Result<(), WordCaptureError> {
        let settings = self.ports.store.load()?;
        if settings.enabled && self.ports.selection.supported() {
            self.ports.hotkey.bind(Some(&settings.shortcut))?;
        }
        Ok(())
    }

    pub fn overview(&self) -> Result<WordCaptureOverview, WordCaptureError> {
        Ok(WordCaptureOverview {
            settings: self.ports.store.load()?,
            supported: self.ports.selection.supported(),
            access_granted: self.ports.selection.access_granted(),
        })
    }

    pub fn save_settings(
        &self,
        settings: WordCaptureSettings,
    ) -> Result<WordCaptureOverview, WordCaptureError> {
        if !self.ports.selection.supported() {
            return Err(WordCaptureError::Unsupported);
        }
        let settings = WordCaptureSettings {
            shortcut: normalize_shortcut(&settings.shortcut)?,
            ..settings
        };
        let previous = self.ports.store.load()?;
        let bound = settings.enabled.then_some(settings.shortcut.as_str());
        if let Err(error) = self.ports.hotkey.bind(bound) {
            let restore = previous.enabled.then_some(previous.shortcut.as_str());
            self.ports.hotkey.bind(restore)?;
            return Err(error);
        }
        self.ports.store.save(&settings)?;
        let turned_on = settings.enabled && !previous.enabled;
        if turned_on && !self.ports.selection.access_granted() {
            self.ports.selection.request_access();
        }
        self.overview()
    }

    pub fn request_access(&self) {
        self.ports.selection.request_access();
    }

    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn capture(&self) {
        let selection = self
            .ports
            .selection
            .access_granted()
            .then(|| self.ports.selection.read());
        let id = {
            let Ok(mut latest) = self.latest.lock() else {
                return;
            };
            let id = latest
                .as_ref()
                .map_or(1, |previous| previous.id.wrapping_add(1));
            *latest = Some(capture(id, selection));
            id
        };
        self.ports.panel.show(id);
    }

    pub fn current(&self) -> Option<WordCapture> {
        self.latest.lock().ok().and_then(|latest| latest.clone())
    }

    pub fn save_word(&self, phrase: &str, meaning: &str) -> Result<SavedWord, WordCaptureError> {
        self.ports.phrases.save(phrase.trim(), meaning.trim())
    }
}
