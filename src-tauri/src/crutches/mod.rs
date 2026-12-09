pub mod commands;
mod domain;
mod error;
mod infra;
mod ports;
mod service;

pub(crate) use domain::connectors::is_connector_hit;
pub(crate) use domain::counting::{example_in, uses_in_answers, words_in_answers};
pub(crate) use domain::target::{calm_streak, is_calm_use, CALM_NEEDED, MIN_WORDS};
pub use infra::{ClaudeCrutchJudge, SessionCrutchStore};
pub use service::{CrutchQueue, CrutchService};

#[cfg(test)]
mod test_support;
