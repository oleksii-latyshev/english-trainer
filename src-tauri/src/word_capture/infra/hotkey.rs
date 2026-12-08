use crate::word_capture::{error::WordCaptureError, ports::Hotkey};
use std::sync::Mutex;
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

pub struct GlobalHotkey {
    app: AppHandle,
    bound: Mutex<Option<Shortcut>>,
}

impl GlobalHotkey {
    pub fn new(app: AppHandle) -> Self {
        Self {
            app,
            bound: Mutex::new(None),
        }
    }
}

impl Hotkey for GlobalHotkey {
    fn bind(&self, shortcut: Option<&str>) -> Result<(), WordCaptureError> {
        let mut bound = self
            .bound
            .lock()
            .map_err(|_| WordCaptureError::ShortcutTaken)?;
        if let Some(previous) = bound.take() {
            if let Err(error) = self.app.global_shortcut().unregister(previous) {
                crate::diagnostics::log(
                    "word-capture",
                    format_args!("Could not release the shortcut: {error}"),
                );
            }
        }
        let Some(raw) = shortcut else {
            return Ok(());
        };
        let parsed: Shortcut = raw
            .parse()
            .map_err(|_| WordCaptureError::InvalidShortcut)?;
        self.app
            .global_shortcut()
            .register(parsed)
            .map_err(|_| WordCaptureError::ShortcutTaken)?;
        *bound = Some(parsed);
        Ok(())
    }
}
