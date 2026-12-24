use super::domain::view::{AnswerShape, ConnectorCard, CrutchCard};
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

#[tauri::command]
pub async fn get_connector_card(
    service: tauri::State<'_, CrutchService>,
    session_id: u64,
) -> Result<Option<ConnectorCard>, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.connector_card(session_id))
        .await
        .map_err(IpcError::task_failed(
            "Could not read your linking word of the week.",
        ))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn get_answer_shape(
    service: tauri::State<'_, CrutchService>,
    session_id: u64,
) -> Result<Option<AnswerShape>, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.answer_shape(session_id))
        .await
        .map_err(IpcError::task_failed(
            "Could not read the shape of your answer.",
        ))?
        .map_err(IpcError::from)
}
