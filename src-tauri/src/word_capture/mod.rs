pub mod commands;
mod domain;
mod error;
pub mod infra;
pub mod ports;
mod service;
#[cfg(test)]
mod tests;

pub use service::{WordCapturePorts, WordCaptureService};
