pub mod commands;
mod error;
pub(crate) mod infra;
mod memory_translations;
mod ports;
pub mod recall;
pub mod review_commands;
pub(crate) mod review_material;
mod review_rules;
mod review_service;
mod service;
#[cfg(test)]
pub(crate) mod test_memory;
pub mod usage_queue;
mod usage_rules;
mod usage_service;
mod validation;

pub mod calque;
pub mod focus_rule;
pub mod habits;
pub mod memory_recall;
pub(crate) mod mistake_practice;
pub mod models;
pub mod normalization;
pub mod phrase_kind;
pub mod scheduling;
pub mod session_stats;
pub mod usage;

pub use error::LearningError;
#[cfg(test)]
pub(crate) use infra::has_cue_exposure_before;
pub(crate) use infra::ids::now_ms;
pub(crate) use infra::{
    daily_plan, record_cue_exposure, record_daily_recall, recurring_mistakes, save_turn_feedback,
};
pub use infra::{memory_translated_notifier, NativeCardTranslator, SessionLearningStore};
pub use memory_recall::{
    is_safe_phrase_cue, MemoryRecallResult, MemoryReviewItem, MemoryReviewRun,
};
pub use memory_translations::{spawn_translation_thread, MemoryTranslations};
pub use models::{
    CardOrigin, CardTranslation, LearningItemType, LearningMemoryView, LearningStatus,
    MistakeRecord, PhraseCardOrigin, PhraseCardRecord, PhraseOrigin, ReviewResponse,
};
pub use normalization::{contains_phrase, mistake_normalized_key, normalize_phrase};
pub use phrase_kind::phrase_kind;
pub use review_service::ReviewService;
pub use scheduling::{calculate_next_review, MS_PER_DAY};
pub use service::LearningService;
pub use usage::{
    contains_normalized_words, is_eligible_target_length, is_independent_success,
    is_rejected_by_sources, project_mastery_state, MemoryUsageEvidence, TurnUsageAssessment,
    UsageAssessmentFinding, UsageCandidate, UsageEventRecord, UsageOutcome, MAX_EXCERPT_CHARS,
    MIN_CONFIDENCE,
};
pub use usage_queue::{UsageReviewQueue, UsageReviewWorker, QUOTA_PAUSE, RETRY_DELAY};
pub use usage_service::UsageReviewService;

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[cfg(test)]
#[path = "usage_tests.rs"]
mod usage_tests;

#[cfg(test)]
mod review_service_tests;
#[cfg(test)]
mod usage_queue_tests;
#[cfg(test)]
mod usage_service_tests;
#[cfg(test)]
mod usage_session_tests;
#[cfg(test)]
mod usage_test_support;
