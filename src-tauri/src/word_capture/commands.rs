use super::{
    domain::{SavedWord, WordCapture, WordCaptureOverview, WordCaptureSettings},
    error::WordCaptureError,
    WordCaptureService,
};
use crate::core::IpcError;

async fn run<T, F>(
    service: tauri::State<'_, WordCaptureService>,
    failure: &'static str,
    work: F,
) -> Result<T, IpcError>
where
    T: Send + 'static,
    F: FnOnce(&WordCaptureService) -> Result<T, WordCaptureError> + Send + 'static,
{
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || work(&service))
        .await
        .map_err(IpcError::task_failed(failure))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn get_word_capture_overview(
    service: tauri::State<'_, WordCaptureService>,
) -> Result<WordCaptureOverview, IpcError> {
    run(
        service,
        "Could not read the shortcut settings.",
        |service| service.overview(),
    )
    .await
}

#[tauri::command]
pub async fn save_word_capture_settings(
    service: tauri::State<'_, WordCaptureService>,
    settings: WordCaptureSettings,
) -> Result<WordCaptureOverview, IpcError> {
    run(
        service,
        "Could not save the shortcut settings.",
        move |service| service.save_settings(settings),
    )
    .await
}

#[tauri::command]
pub fn request_word_capture_access(service: tauri::State<'_, WordCaptureService>) {
    service.request_access();
}

#[tauri::command]
pub fn current_word_capture(service: tauri::State<'_, WordCaptureService>) -> Option<WordCapture> {
    service.current()
}

#[tauri::command(rename_all = "snake_case")]
pub async fn save_captured_word(
    service: tauri::State<'_, WordCaptureService>,
    phrase: String,
    meaning: String,
) -> Result<SavedWord, IpcError> {
    run(service, "Could not save the word.", move |service| {
        service.save_word(&phrase, &meaning)
    })
    .await
}

#[tauri::command]
pub fn hide_word_capture_panel(app: tauri::AppHandle) {
    #[cfg(target_os = "macos")]
    super::infra::panel::hide_panel(&app);
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}
