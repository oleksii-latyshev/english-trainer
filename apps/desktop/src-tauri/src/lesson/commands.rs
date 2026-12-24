use super::{
    domain::{DailyLessonView, LessonLength, LessonStep, StepEvidence},
    LessonService,
};
use crate::core::IpcError;

#[tauri::command]
pub async fn get_lesson(
    service: tauri::State<'_, LessonService>,
) -> Result<Option<DailyLessonView>, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.today())
        .await
        .map_err(IpcError::task_failed("Could not read today's lesson."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn start_lesson(
    service: tauri::State<'_, LessonService>,
    length: LessonLength,
) -> Result<DailyLessonView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.start(length))
        .await
        .map_err(IpcError::task_failed("Could not start today's lesson."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn complete_lesson_step(
    service: tauri::State<'_, LessonService>,
    step: LessonStep,
    session_id: Option<u64>,
    words_per_minute: Option<u32>,
) -> Result<DailyLessonView, IpcError> {
    let service = service.inner().clone();
    let evidence = StepEvidence {
        session_id,
        words_per_minute,
    };
    tauri::async_runtime::spawn_blocking(move || service.complete(step, evidence))
        .await
        .map_err(IpcError::task_failed("Could not save the lesson step."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn skip_lesson_step(
    service: tauri::State<'_, LessonService>,
    step: LessonStep,
) -> Result<DailyLessonView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.skip(step))
        .await
        .map_err(IpcError::task_failed("Could not skip the lesson step."))?
        .map_err(IpcError::from)
}
