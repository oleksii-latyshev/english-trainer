use super::{
    domain::{shadow, GapCheck, ModelAnswerView, ShadowTake},
    ModelAnswerService,
};
use crate::core::IpcError;

#[tauri::command]
pub async fn prepare_model_answer(
    service: tauri::State<'_, ModelAnswerService>,
    topic_id: String,
    topic_custom: Option<String>,
) -> Result<ModelAnswerView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service.prepare(&topic_id, topic_custom.as_deref())
    })
    .await
    .map_err(IpcError::task_failed("Could not prepare the model answer."))?
    .map_err(IpcError::from)
}

#[tauri::command]
pub async fn get_model_answer(
    service: tauri::State<'_, ModelAnswerService>,
) -> Result<ModelAnswerView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.today())
        .await
        .map_err(IpcError::task_failed("Could not read the model answer."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn check_shadow_take(
    service: tauri::State<'_, ModelAnswerService>,
    index: u32,
    transcript: String,
) -> Result<ShadowTake, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.check_take(index, &transcript))
        .await
        .map_err(IpcError::task_failed("Could not check your take."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub fn check_shadow_chunk(chunk: String, transcript: String) -> ShadowTake {
    shadow::check_take(&chunk, &transcript)
}

#[tauri::command]
pub async fn check_phrase_gap(
    service: tauri::State<'_, ModelAnswerService>,
    index: u32,
    typed: String,
) -> Result<GapCheck, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.check_gap(index, &typed))
        .await
        .map_err(IpcError::task_failed("Could not check your answer."))?
        .map_err(IpcError::from)
}
