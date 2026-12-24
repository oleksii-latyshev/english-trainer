use super::{domain::SystemPermissions, infra};
use crate::core::IpcError;

#[tauri::command]
pub async fn get_system_permissions() -> Result<Option<SystemPermissions>, IpcError> {
    tauri::async_runtime::spawn_blocking(infra::read)
        .await
        .map_err(IpcError::task_failed(
            "Could not read the macOS permissions.",
        ))
}
