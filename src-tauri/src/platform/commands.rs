use super::{current, Platform};

#[tauri::command]
pub fn get_platform() -> Platform {
    current()
}
