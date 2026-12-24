use crate::word_capture::{
    domain::WordCaptureSettings, error::WordCaptureError, ports::SettingsStore,
};
use std::path::PathBuf;

pub struct FileSettingsStore {
    path: PathBuf,
}

impl FileSettingsStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl SettingsStore for FileSettingsStore {
    fn load(&self) -> Result<WordCaptureSettings, WordCaptureError> {
        match std::fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(WordCaptureError::storage("read")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Ok(WordCaptureSettings::default())
            }
            Err(error) => Err(WordCaptureError::storage("read")(error)),
        }
    }

    fn save(&self, settings: &WordCaptureSettings) -> Result<(), WordCaptureError> {
        let bytes =
            serde_json::to_vec_pretty(settings).map_err(WordCaptureError::storage("save"))?;
        let temporary = self.path.with_extension("json.tmp");
        std::fs::write(&temporary, bytes).map_err(WordCaptureError::storage("save"))?;
        std::fs::rename(&temporary, &self.path).map_err(WordCaptureError::storage("save"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_start_off_and_survive_a_restart() {
        let folder = std::env::temp_dir().join(format!("word-capture-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let store = FileSettingsStore::new(folder.join("word-capture.json"));
        assert_eq!(store.load().unwrap(), WordCaptureSettings::default());
        assert!(!store.load().unwrap().enabled);

        let settings = WordCaptureSettings {
            enabled: true,
            shortcut: "Control+Alt+D".into(),
        };
        store.save(&settings).unwrap();

        assert_eq!(
            FileSettingsStore::new(folder.join("word-capture.json"))
                .load()
                .unwrap(),
            settings
        );
        std::fs::remove_dir_all(folder).unwrap();
    }
}
