use super::domain::run::DrillStep;
use super::domain::translation::PhraseTranslation;
use super::domain::view::{PhraseDrillAnswered, PhraseDrillView};
use super::DrillService;
use crate::core::IpcError;

#[tauri::command]
pub async fn start_phrase_drill(
    service: tauri::State<'_, DrillService>,
    session_id: Option<u64>,
) -> Result<PhraseDrillView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.start(session_id))
        .await
        .map_err(IpcError::task_failed("Could not open the phrase drill."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn answer_phrase_drill(
    service: tauri::State<'_, DrillService>,
    session_id: u64,
    item: u32,
    step: DrillStep,
    try_number: u8,
    answer: String,
) -> Result<PhraseDrillAnswered, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service.answer(session_id, item, step, try_number, &answer)
    })
    .await
    .map_err(IpcError::task_failed("Could not check your answer."))?
    .map_err(IpcError::from)
}

#[tauri::command]
pub async fn retry_phrase_drill(
    service: tauri::State<'_, DrillService>,
    session_id: u64,
) -> Result<PhraseDrillView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.retry(session_id))
        .await
        .map_err(IpcError::task_failed("Could not retry the phrases."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn translate_phrase_drill_item(
    service: tauri::State<'_, DrillService>,
    session_id: u64,
    item: u32,
) -> Result<PhraseTranslation, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.translate(session_id, item))
        .await
        .map_err(IpcError::task_failed("Could not translate the phrase."))?
        .map_err(IpcError::from)
}
