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
