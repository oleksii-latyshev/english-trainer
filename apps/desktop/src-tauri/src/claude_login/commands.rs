use super::{domain::ClaudeLogin, LoginService};
use crate::core::IpcError;

#[tauri::command]
pub async fn get_claude_login(
    service: tauri::State<'_, LoginService>,
) -> Result<ClaudeLogin, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.check())
        .await
        .map_err(IpcError::task_failed(
            "Could not check the Claude Code sign-in.",
        ))?
        .map_err(IpcError::from)
}
