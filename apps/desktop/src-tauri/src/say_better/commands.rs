use super::domain::view::{SayBetterOverview, SayBetterResult, SayBetterRun};
use super::SayBetterService;
use crate::core::IpcError;

#[tauri::command]
pub async fn get_say_better_overview(
    service: tauri::State<'_, SayBetterService>,
) -> Result<SayBetterOverview, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.overview())
        .await
        .map_err(IpcError::task_failed(
            "Could not read your earlier answers.",
        ))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn start_say_better_run(
    service: tauri::State<'_, SayBetterService>,
) -> Result<SayBetterRun, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.start())
        .await
        .map_err(IpcError::task_failed("Could not start the review."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn answer_say_better_card(
    service: tauri::State<'_, SayBetterService>,
    session_id: u64,
    sequence: u32,
    transcript: String,
) -> Result<SayBetterResult, IpcError> {
    let service = service.inner().clone();
    let sequence = usize::try_from(sequence).unwrap_or(usize::MAX);
    tauri::async_runtime::spawn_blocking(move || service.answer(session_id, sequence, &transcript))
        .await
        .map_err(IpcError::task_failed("Could not check your answer."))?
        .map_err(IpcError::from)
}
