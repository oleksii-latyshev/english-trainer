use crate::word_capture::{
    domain::RawSelection,
    error::WordCaptureError,
    ports::{CapturePanel, Hotkey, SelectionSource},
};

pub struct Unsupported;

impl SelectionSource for Unsupported {
    fn supported(&self) -> bool {
        false
    }

    fn access_granted(&self) -> bool {
        false
    }

    fn request_access(&self) {}

    fn read(&self) -> RawSelection {
        RawSelection::default()
    }
}

impl Hotkey for Unsupported {
    fn bind(&self, shortcut: Option<&str>) -> Result<(), WordCaptureError> {
        match shortcut {
            Some(_) => Err(WordCaptureError::Unsupported),
            None => Ok(()),
        }
    }
}

impl CapturePanel for Unsupported {
    fn show(&self, _capture_id: u32) {}
}
