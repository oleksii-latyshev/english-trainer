mod adapters;
mod file_store;
mod local_clock;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub mod panel;
mod scheduler;

pub use adapters::{LearningMemory, SessionFocus};
pub use file_store::FileCheckInStore;
pub use local_clock::SystemLocalClock;
#[cfg(target_os = "macos")]
pub use macos::{listen_for_nudge_clicks, NotificationNudger, ScreenSurroundings};
pub use scheduler::start_scheduler;

#[cfg(not(target_os = "macos"))]
mod elsewhere {
    use crate::check_in::{
        constructions::Construction,
        domain::Surroundings,
        ports::{Nudger, SurroundingsProbe},
    };

    pub struct NoNudges;

    impl Nudger for NoNudges {
        fn ask_permission(&self) {}
        fn nudge(&self, _construction: &Construction) {}
        fn withdraw(&self) {}
    }

    impl SurroundingsProbe for NoNudges {
        fn surroundings(&self) -> Surroundings {
            Surroundings {
                full_screen_app_in_front: false,
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub use elsewhere::NoNudges;
