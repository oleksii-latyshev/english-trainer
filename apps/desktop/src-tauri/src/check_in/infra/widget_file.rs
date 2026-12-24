use crate::check_in::{error::CheckInError, ports::WidgetShelf, widget::WidgetSnapshot};
use std::path::PathBuf;

extern "C" {
    fn english_trainer_reload_widgets();
}

pub struct WidgetFile {
    path: PathBuf,
}

impl WidgetFile {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            path: folder.join("snapshot.json"),
        }
    }
}

impl WidgetShelf for WidgetFile {
    fn show(&self, snapshot: &WidgetSnapshot) -> Result<(), CheckInError> {
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder)
                .map_err(CheckInError::storage("save the widget for"))?;
        }
        let bytes =
            serde_json::to_vec(snapshot).map_err(CheckInError::storage("save the widget for"))?;
        let temporary = self.path.with_extension("json.tmp");
        std::fs::write(&temporary, bytes).map_err(CheckInError::storage("save the widget for"))?;
        std::fs::rename(&temporary, &self.path)
            .map_err(CheckInError::storage("save the widget for"))?;
        unsafe { english_trainer_reload_widgets() };
        Ok(())
    }
}
