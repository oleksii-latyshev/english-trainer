use super::{
    domain::{RetellPrompt, RetellRoundInput},
    service::RetellOutcome,
    RetellingService,
};
use crate::conversation::CoachingQueue;
use crate::core::IpcError;

#[tauri::command]
pub async fn get_retell_prompt(
    service: tauri::State<'_, RetellingService>,
    offset: u32,
) -> Result<RetellPrompt, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.prompt(offset))
        .await
        .map_err(IpcError::task_failed("Could not prepare a prompt."))
}

#[tauri::command]
pub async fn finish_retelling(
    service: tauri::State<'_, RetellingService>,
    prompt: String,
    rounds: Vec<RetellRoundInput>,
) -> Result<RetellOutcome, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.finish(&prompt, &rounds))
        .await
        .map_err(IpcError::task_failed("Could not save your retelling."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn review_retell_round(
    service: tauri::State<'_, RetellingService>,
    coaching: tauri::State<'_, CoachingQueue>,
    session_id: u64,
) -> Result<(), IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.review_last_round(session_id))
        .await
        .map_err(IpcError::task_failed("Could not start the review."))?
        .map_err(IpcError::from)?;
    coaching.answer_saved(session_id);
    coaching.flush(session_id);
    Ok(())
}
