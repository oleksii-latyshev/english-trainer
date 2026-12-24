pub mod commands;
pub(crate) mod domain;
mod error;
mod infra;
mod ports;
mod service;

pub use domain::rules::RuleKey;
pub(crate) use domain::{
    answer::normalize,
    compounds::{compound_runs, joined_compounds},
    say_again::{FixHeard, HeardFix},
    typed_diff::{typed_diff, DiffWord},
    words::{contains_wording, sentence_words, tokens},
};
pub use infra::{
    turn_question, AgyAnswerChecker, AgyLessonProvider, SessionMistakeStore, SystemClock,
    TauriMistakesNotifier,
};
pub use service::{
    FixYesterdayService, LessonQueue, LessonWorker, LockInService, MistakesService,
    PracticeService, SelfFixService, QUOTA_PAUSE,
};

#[cfg(test)]
mod test_support;
