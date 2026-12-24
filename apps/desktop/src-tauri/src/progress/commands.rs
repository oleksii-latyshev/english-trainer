use super::{domain::Progress, ProgressService};
use crate::core::IpcError;

#[tauri::command]
pub async fn get_progress(
    service: tauri::State<'_, ProgressService>,
) -> Result<Progress, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.progress())
        .await
        .map_err(IpcError::task_failed("Could not read your progress."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn set_pace_target(
    service: tauri::State<'_, ProgressService>,
    words_per_minute: u32,
) -> Result<(), IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.set_pace_target(words_per_minute))
        .await
        .map_err(IpcError::task_failed("Could not save your pace target."))?
        .map_err(IpcError::from)
}
