pub mod commands;
mod domain;
mod error;
mod infra;
mod ports;
mod service;
#[cfg(test)]
mod test_support;

pub use infra::{EncryptedTokenStore, HttpNotionApi, SessionExportStore};
pub use service::NotionService;

pub struct SystemClock;

impl ports::Clock for SystemClock {
    fn now_ms(&self) -> i64 {
        crate::learning::now_ms()
    }
}
