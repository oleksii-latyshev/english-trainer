mod daily_phrases_service;
#[cfg(test)]
mod daily_phrases_service_tests;

pub use daily_phrases_service::{spawn_translation_thread, DailyPhrasesService};
