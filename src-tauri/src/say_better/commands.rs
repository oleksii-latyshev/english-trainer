use super::domain::view::{
    RehearsalResult, RehearsalRun, SayBetterOverview, SayBetterResult, SayBetterRun,
};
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

#[tauri::command]
pub async fn start_rehearsal(
    service: tauri::State<'_, SayBetterService>,
    session_id: Option<u64>,
) -> Result<RehearsalRun, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.start_rehearsal(session_id))
        .await
        .map_err(IpcError::task_failed("Could not open Rehearse."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn answer_rehearsal(
    service: tauri::State<'_, SayBetterService>,
    session_id: u64,
    sequence: u32,
    pass: u8,
    transcript: String,
    peeked: bool,
) -> Result<RehearsalResult, IpcError> {
    let service = service.inner().clone();
    let sequence = usize::try_from(sequence).unwrap_or(usize::MAX);
    tauri::async_runtime::spawn_blocking(move || {
        service.answer_rehearsal(session_id, sequence, pass, &transcript, peeked)
    })
    .await
    .map_err(IpcError::task_failed("Could not check your answer."))?
    .map_err(IpcError::from)
}
