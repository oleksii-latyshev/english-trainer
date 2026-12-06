use crate::phrase_drill::domain::run::DrillState;
use crate::phrase_drill::domain::view::PhraseDrillsUpdated;
use crate::phrase_drill::ports::DrillNotifier;
use tauri::{AppHandle, Emitter};

pub struct TauriDrillNotifier {
    handle: AppHandle,
}

impl TauriDrillNotifier {
    pub fn new(handle: AppHandle) -> Self {
        Self { handle }
    }
}

impl DrillNotifier for TauriDrillNotifier {
    fn changed(&self, session_id: u64, state: DrillState) {
        ignore_closed_window(self.handle.emit(
            "phrase-drills-updated",
            PhraseDrillsUpdated { session_id, state },
        ));
    }
}

fn ignore_closed_window(result: tauri::Result<()>) {
    drop(result);
}
