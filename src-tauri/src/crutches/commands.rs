use super::domain::view::CrutchCard;
use super::CrutchService;
use crate::core::IpcError;

#[tauri::command]
pub async fn get_crutch_card(
    service: tauri::State<'_, CrutchService>,
    session_id: u64,
) -> Result<Option<CrutchCard>, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.card(session_id))
        .await
        .map_err(IpcError::task_failed(
            "Could not read your phrase of the week.",
        ))?
        .map_err(IpcError::from)
}
