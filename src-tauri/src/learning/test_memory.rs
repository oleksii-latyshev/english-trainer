use super::{LearningService, PhraseCardOrigin, SessionLearningStore};
use crate::conversation::SessionStore;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_PATH: AtomicUsize = AtomicUsize::new(0);

pub struct TestMemory {
    pub sessions: SessionStore,
    pub learning: LearningService,
    path: std::path::PathBuf,
}

impl TestMemory {
    pub fn open() -> Self {
        let path = std::env::temp_dir().join(format!(
            "english-trainer-test-memory-{}-{}.sqlite3",
            std::process::id(),
            NEXT_PATH.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_file(&path);
        let store = SessionStore::open(&path).unwrap();
        Self {
            learning: LearningService::new(SessionLearningStore::new(store.clone())),
            sessions: store,
            path,
        }
    }

    pub fn origins(&self, phrase: &str) -> Vec<PhraseCardOrigin> {
        self.learning
            .memory()
            .unwrap()
            .phrase_cards
            .into_iter()
            .find(|card| card.phrase == phrase)
            .map(|card| card.origins)
            .unwrap_or_default()
    }
}

impl Drop for TestMemory {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}
