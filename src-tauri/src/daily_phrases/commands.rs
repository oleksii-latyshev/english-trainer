use super::domain::progress::{DailyPhrasesView, PhraseStage, TodayPhrase};
use super::DailyPhrasesService;
use crate::core::IpcError;
use crate::mistakes::domain::practice::InputKind;

#[tauri::command]
pub async fn start_daily_phrases(
    service: tauri::State<'_, DailyPhrasesService>,
) -> Result<DailyPhrasesView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.start())
        .await
        .map_err(IpcError::task_failed(
            "Could not open the phrases of the day.",
        ))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn answer_daily_phrase(
    service: tauri::State<'_, DailyPhrasesService>,
    position: u32,
    stage: PhraseStage,
    answer: Option<String>,
    input: InputKind,
) -> Result<DailyPhrasesView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service.answer(position, stage, answer.as_deref(), input)
    })
    .await
    .map_err(IpcError::task_failed("Could not save your answer."))?
    .map_err(IpcError::from)
}

#[tauri::command]
pub async fn answer_earlier_phrase(
    service: tauri::State<'_, DailyPhrasesService>,
    position: u32,
    answer: Option<String>,
    input: InputKind,
) -> Result<DailyPhrasesView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service.answer_earlier(position, answer.as_deref(), input)
    })
    .await
    .map_err(IpcError::task_failed("Could not save your answer."))?
    .map_err(IpcError::from)
}

#[tauri::command]
pub async fn get_today_phrases(
    service: tauri::State<'_, DailyPhrasesService>,
) -> Result<Vec<TodayPhrase>, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.today())
        .await
        .map_err(IpcError::task_failed("Could not read today's phrases."))?
        .map_err(IpcError::from)
}
