use crate::check_in::{
    domain::{CheckInSettings, NudgeState},
    error::CheckInError,
    ports::CheckInStore,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Stored {
    #[serde(default)]
    settings: CheckInSettings,
    #[serde(default)]
    state: NudgeState,
}

pub struct FileCheckInStore {
    path: PathBuf,
    write: Mutex<()>,
}

impl FileCheckInStore {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            write: Mutex::new(()),
        }
    }

    fn read(&self) -> Result<Stored, CheckInError> {
        match std::fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(CheckInError::storage("read")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Stored::default()),
            Err(error) => Err(CheckInError::storage("read")(error)),
        }
    }

    fn update(&self, change: impl FnOnce(&mut Stored)) -> Result<(), CheckInError> {
        let _guard = self
            .write
            .lock()
            .map_err(|_| CheckInError::storage("save")(std::io::Error::other("poisoned")))?;
        let mut stored = self.read()?;
        change(&mut stored);
        let bytes = serde_json::to_vec_pretty(&stored).map_err(CheckInError::storage("save"))?;
        let temporary = self.path.with_extension("json.tmp");
        std::fs::write(&temporary, bytes).map_err(CheckInError::storage("save"))?;
        std::fs::rename(&temporary, &self.path).map_err(CheckInError::storage("save"))
    }
}

impl CheckInStore for FileCheckInStore {
    fn settings(&self) -> Result<CheckInSettings, CheckInError> {
        Ok(self.read()?.settings)
    }

    fn save_settings(&self, settings: &CheckInSettings) -> Result<(), CheckInError> {
        self.update(|stored| stored.settings = *settings)
    }

    fn state(&self) -> Result<NudgeState, CheckInError> {
        Ok(self.read()?.state)
    }

    fn save_state(&self, state: &NudgeState) -> Result<(), CheckInError> {
        self.update(|stored| stored.state = state.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_in::domain::PromptsPerDay;

    fn store() -> (
        FileCheckInStore,
        crate::providers::agy::runner::ScratchDirectory,
    ) {
        let directory = crate::providers::agy::runner::ScratchDirectory::new().unwrap();
        let store = FileCheckInStore::new(directory.path().join("check-ins.json"));
        (store, directory)
    }

    #[test]
    fn a_missing_file_reads_as_defaults_with_nudges_off() {
        let (store, _directory) = store();
        assert_eq!(store.settings().unwrap(), CheckInSettings::default());
        assert_eq!(store.state().unwrap(), NudgeState::default());
    }

    #[test]
    fn settings_and_state_survive_a_new_store_on_the_same_file() {
        let (store, directory) = store();
        let settings = CheckInSettings {
            nudges: true,
            per_day: PromptsPerDay::Often,
            ..CheckInSettings::default()
        };
        store.save_settings(&settings).unwrap();
        let state = NudgeState {
            last_nudge_ms: Some(7),
            ..NudgeState::default()
        };
        store.save_state(&state).unwrap();
        let reopened = FileCheckInStore::new(directory.path().join("check-ins.json"));
        assert_eq!(reopened.settings().unwrap(), settings);
        assert_eq!(reopened.state().unwrap(), state);
    }

    #[test]
    fn a_damaged_file_is_a_storage_error() {
        let (store, directory) = store();
        std::fs::write(directory.path().join("check-ins.json"), b"{not json").unwrap();
        assert!(matches!(
            store.settings(),
            Err(CheckInError::Storage { .. })
        ));
    }
}
