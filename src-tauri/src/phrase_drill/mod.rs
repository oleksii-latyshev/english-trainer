pub mod commands;
mod domain;
mod error;
mod infra;
mod ports;
mod service;

pub(crate) use domain::content::DrillContent;
pub use infra::{
    BackgroundDrillProvider, NativePhraseTranslator, SessionDrillStore, SystemClock,
    TauriDrillNotifier,
};
pub use ports::DrillKick;
pub use service::{DrillQueue, DrillService, DrillWorker};

#[cfg(test)]
pub(crate) use domain::content::{build_of, DrillBuild, RawBuild};
#[cfg(test)]
mod test_support;

#[cfg(test)]
pub(crate) fn test_content() -> DrillContent {
    test_support::good_content()
}
