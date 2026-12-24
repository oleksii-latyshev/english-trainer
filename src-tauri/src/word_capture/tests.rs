use super::{
    domain::{CaptureAccess, RawSelection, SavedWord, WordCaptureSettings},
    error::WordCaptureError,
    infra::LearningPhraseBook,
    ports::{CapturePanel, Hotkey, PhraseBook, SelectionSource, SettingsStore},
    WordCapturePorts, WordCaptureService,
};
use crate::conversation::SessionStore;
use crate::learning::{LearningService, LearningStatus, SessionLearningStore, MS_PER_DAY};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Fakes {
    settings: Mutex<WordCaptureSettings>,
    granted: Mutex<bool>,
    access_requests: Mutex<usize>,
    selection: Mutex<RawSelection>,
    taken: Mutex<Vec<String>>,
    bound: Mutex<Option<String>>,
    shown: Mutex<Vec<u32>>,
}

impl SettingsStore for Fakes {
    fn load(&self) -> Result<WordCaptureSettings, WordCaptureError> {
        Ok(self.settings.lock().unwrap().clone())
    }

    fn save(&self, settings: &WordCaptureSettings) -> Result<(), WordCaptureError> {
        *self.settings.lock().unwrap() = settings.clone();
        Ok(())
    }
}

impl SelectionSource for Fakes {
    fn supported(&self) -> bool {
        true
    }

    fn access_granted(&self) -> bool {
        *self.granted.lock().unwrap()
    }

    fn request_access(&self) {
        *self.access_requests.lock().unwrap() += 1;
    }

    fn read(&self) -> RawSelection {
        self.selection.lock().unwrap().clone()
    }
}

impl Hotkey for Fakes {
    fn bind(&self, shortcut: Option<&str>) -> Result<(), WordCaptureError> {
        if let Some(shortcut) = shortcut {
            if self
                .taken
                .lock()
                .unwrap()
                .iter()
                .any(|taken| taken == shortcut)
            {
                *self.bound.lock().unwrap() = None;
                return Err(WordCaptureError::ShortcutTaken);
            }
        }
        *self.bound.lock().unwrap() = shortcut.map(str::to_string);
        Ok(())
    }
}

impl CapturePanel for Fakes {
    fn show(&self, capture_id: u32) {
        self.shown.lock().unwrap().push(capture_id);
    }
}

struct NoPhrases;

impl PhraseBook for NoPhrases {
    fn save(&self, _: &str, _: &str) -> Result<SavedWord, WordCaptureError> {
        Err(WordCaptureError::Unsupported)
    }
}

fn service(fakes: &Arc<Fakes>) -> WordCaptureService {
    WordCaptureService::new(WordCapturePorts {
        store: fakes.clone(),
        selection: fakes.clone(),
        hotkey: fakes.clone(),
        panel: fakes.clone(),
        phrases: Arc::new(NoPhrases),
    })
}

fn turned_on(shortcut: &str) -> WordCaptureSettings {
    WordCaptureSettings {
        enabled: true,
        shortcut: shortcut.into(),
    }
}

#[test]
fn it_stays_off_until_the_learner_turns_it_on() {
    let fakes = Arc::new(Fakes::default());
    service(&fakes).start().unwrap();
    assert_eq!(*fakes.bound.lock().unwrap(), None);
    assert_eq!(*fakes.access_requests.lock().unwrap(), 0);
}

#[test]
fn turning_it_on_binds_the_shortcut_and_asks_for_access_once() {
    let fakes = Arc::new(Fakes::default());
    let overview = service(&fakes)
        .save_settings(turned_on("ctrl+option+d"))
        .unwrap();

    assert_eq!(overview.settings.shortcut, "Control+Alt+D");
    assert_eq!(
        fakes.bound.lock().unwrap().as_deref(),
        Some("Control+Alt+D")
    );
    assert_eq!(*fakes.access_requests.lock().unwrap(), 1);
    assert!(!overview.access_granted);
}

#[test]
fn changing_the_shortcut_does_not_ask_for_access_again() {
    let fakes = Arc::new(Fakes::default());
    let words = service(&fakes);
    words.save_settings(turned_on("Control+Alt+E")).unwrap();
    words.save_settings(turned_on("Control+Alt+D")).unwrap();
    assert_eq!(*fakes.access_requests.lock().unwrap(), 1);
}

#[test]
fn turning_it_off_releases_the_shortcut() {
    let fakes = Arc::new(Fakes::default());
    let words = service(&fakes);
    words.save_settings(turned_on("Control+Alt+E")).unwrap();
    words
        .save_settings(WordCaptureSettings {
            enabled: false,
            shortcut: "Control+Alt+E".into(),
        })
        .unwrap();
    assert_eq!(*fakes.bound.lock().unwrap(), None);
    assert!(!fakes.settings.lock().unwrap().enabled);
}

#[test]
fn a_taken_shortcut_keeps_the_previous_one() {
    let fakes = Arc::new(Fakes::default());
    let words = service(&fakes);
    words.save_settings(turned_on("Control+Alt+E")).unwrap();
    fakes.taken.lock().unwrap().push("Super+Space".into());

    let result = words.save_settings(turned_on("Cmd+Space"));

    assert!(matches!(result, Err(WordCaptureError::ShortcutTaken)));
    assert_eq!(
        fakes.bound.lock().unwrap().as_deref(),
        Some("Control+Alt+E")
    );
    assert_eq!(fakes.settings.lock().unwrap().shortcut, "Control+Alt+E");
}

#[test]
fn an_invalid_shortcut_changes_nothing() {
    let fakes = Arc::new(Fakes::default());
    let result = service(&fakes).save_settings(turned_on("Shift+E"));
    assert!(matches!(result, Err(WordCaptureError::InvalidShortcut)));
    assert_eq!(
        *fakes.settings.lock().unwrap(),
        WordCaptureSettings::default()
    );
}

#[test]
fn without_access_the_panel_explains_and_reads_nothing() {
    let fakes = Arc::new(Fakes::default());
    *fakes.selection.lock().unwrap() = RawSelection {
        selected: "secret".into(),
        surrounding: None,
    };
    let words = service(&fakes);

    words.capture();

    let capture = words.current().unwrap();
    assert_eq!(capture.access, CaptureAccess::Needed);
    assert_eq!(capture.text, "");
    assert_eq!(*fakes.shown.lock().unwrap(), [capture.id]);
}

#[test]
fn each_capture_reads_the_selection_and_gets_a_new_id() {
    let fakes = Arc::new(Fakes::default());
    *fakes.granted.lock().unwrap() = true;
    *fakes.selection.lock().unwrap() = RawSelection {
        selected: " ballpark figure ".into(),
        surrounding: Some("Give me a ballpark figure for it. Thanks.".into()),
    };
    let words = service(&fakes);

    words.capture();
    words.capture();

    let capture = words.current().unwrap();
    assert_eq!(capture.text, "ballpark figure");
    assert_eq!(capture.context, "Give me a ballpark figure for it.");
    assert_eq!(*fakes.shown.lock().unwrap(), [1, 2]);
    assert_eq!(capture.id, 2);
}

fn real_memory() -> (SessionStore, LearningService, std::path::PathBuf) {
    let path = std::env::temp_dir().join(format!(
        "english-trainer-word-capture-{}-{:?}.sqlite3",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_file(&path);
    let store = SessionStore::open(&path).unwrap();
    let learning = LearningService::new(SessionLearningStore::new(store.clone()));
    (store, learning, path)
}

#[test]
fn a_saved_word_enters_the_review_schedule_for_tomorrow() {
    let (_store, learning, path) = real_memory();
    let book = LearningPhraseBook::new(learning.clone());
    let before = crate::learning::now_ms();

    let saved = book.save("ballpark figure", "A rough number.").unwrap();

    assert!(!saved.already_saved);
    assert_eq!(saved.card.phrase, "ballpark figure");
    assert_eq!(saved.card.meaning_or_note, "A rough number.");
    assert_eq!(saved.card.session_id, None);
    assert_eq!(saved.card.origins.len(), 1);
    assert_eq!(
        saved.card.origins[0].origin,
        crate::learning::PhraseOrigin::OtherApp
    );
    assert_eq!(saved.card.status, LearningStatus::Learning);
    assert_eq!(saved.card.interval_days, 1);
    assert!(saved.card.next_review_at >= before + MS_PER_DAY);
    assert!(!saved.card.is_due);
    let memory = learning.memory().unwrap();
    assert_eq!(memory.phrase_cards.len(), 1);
    assert_eq!(memory.due_count, 0);
    let _ = std::fs::remove_file(path);
}

#[test]
fn saving_the_same_word_again_reports_it_and_keeps_one_card() {
    let (_store, learning, path) = real_memory();
    let book = LearningPhraseBook::new(learning.clone());

    let first = book.save("Ballpark figure", "").unwrap();
    let second = book.save("ballpark  figure", "").unwrap();

    assert!(!first.already_saved);
    assert!(second.already_saved);
    assert_eq!(first.card.id, second.card.id);
    assert_eq!(learning.memory().unwrap().phrase_cards.len(), 1);
    let _ = std::fs::remove_file(path);
}

#[test]
fn a_due_saved_word_reaches_check_ins_and_evas_questions() {
    let (store, learning, path) = real_memory();
    let book = LearningPhraseBook::new(learning.clone());
    book.save("circle back", "Return to a topic later.")
        .unwrap();
    store
        .with_connection(|connection| {
            connection.execute("UPDATE phrase_cards SET next_review_at = 0", [])
        })
        .unwrap();

    assert_eq!(learning.memory().unwrap().due_count, 1);
    let target = store.with_database(|database, _| {
        let current = database.create_session("Q?").unwrap();
        database.next_learning_target(current, &[], false).unwrap()
    });
    let target = target.unwrap();
    assert_eq!(target.prompt.kind, "phrase");
    let _ = std::fs::remove_file(path);
}
