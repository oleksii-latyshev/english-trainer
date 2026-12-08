mod file_store;
mod phrase_book;
#[cfg(target_os = "macos")]
mod hotkey;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub mod panel;
#[cfg(not(target_os = "macos"))]
mod elsewhere;

pub use file_store::FileSettingsStore;
pub use phrase_book::LearningPhraseBook;

#[cfg(target_os = "macos")]
pub use hotkey::GlobalHotkey;
#[cfg(target_os = "macos")]
pub use macos::AccessibilitySelection;
#[cfg(target_os = "macos")]
pub use panel::WindowPanel;

#[cfg(not(target_os = "macos"))]
pub use elsewhere::Unsupported;
