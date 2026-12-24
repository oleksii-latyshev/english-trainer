mod adapters;
#[cfg(target_os = "macos")]
pub mod card;
#[cfg(target_os = "macos")]
mod choosing_nudger;
mod file_store;
mod local_clock;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub mod panel;
mod review_shelf;
mod scheduler;
#[cfg(target_os = "macos")]
mod signals;
#[cfg(target_os = "macos")]
mod widget_file;

pub use adapters::{LearningMemory, LessonPhrases, SessionFocus};
#[cfg(target_os = "macos")]
pub use choosing_nudger::ChoosingNudger;
pub use file_store::FileCheckInStore;
pub use local_clock::SystemLocalClock;
#[cfg(target_os = "macos")]
pub use macos::{listen_for_nudge_clicks, notification_center, NotificationNudger};
pub use review_shelf::{ClaudeSelfTalkCoach, SessionReviewShelf};
pub use scheduler::start_scheduler;
#[cfg(target_os = "macos")]
pub use signals::MacSignals;
#[cfg(target_os = "macos")]
pub use widget_file::WidgetFile;

#[cfg(not(target_os = "macos"))]
mod elsewhere {
    use crate::check_in::{
        breakpoints::Signals,
        domain::NudgeKind,
        error::CheckInError,
        ports::{Nudger, SignalsProbe, WidgetShelf},
        widget::WidgetSnapshot,
    };

    pub struct NoNudges;

    impl Nudger for NoNudges {
        fn ask_permission(&self) {}
        fn nudge(&self, _kind: NudgeKind, _body: &str, _as_card: bool) {}
        fn withdraw(&self) {}
    }

    impl SignalsProbe for NoNudges {
        fn signals(&self) -> Signals {
            Signals::default()
        }
    }

    impl WidgetShelf for NoNudges {
        fn show(&self, _snapshot: &WidgetSnapshot) -> Result<(), CheckInError> {
            Ok(())
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub use elsewhere::NoNudges;
