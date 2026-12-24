use super::{
    domain::{SpokenPartCheck, WorkFeedback, WorkKind, WorkSituation},
    WorkWritingService,
};
use crate::core::IpcError;

#[tauri::command]
pub async fn get_work_situation(
    service: tauri::State<'_, WorkWritingService>,
    kind: WorkKind,
    offset: u32,
) -> Result<WorkSituation, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.situation(kind, offset))
        .await
        .map_err(IpcError::task_failed("Could not prepare a situation."))
}

#[tauri::command]
pub async fn check_work_message(
    service: tauri::State<'_, WorkWritingService>,
    situation: WorkSituation,
    draft: String,
) -> Result<WorkFeedback, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.check_message(&situation, &draft))
        .await
        .map_err(IpcError::task_failed("Could not check your message."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn check_work_spoken_part(
    service: tauri::State<'_, WorkWritingService>,
    part: String,
    transcript: String,
) -> Result<SpokenPartCheck, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.check_spoken_part(&part, &transcript))
        .await
        .map_err(IpcError::task_failed("Could not check what you said."))
}
