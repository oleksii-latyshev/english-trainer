use super::domain::{check::SayItCheck, prompt::SayItPrompt};
use super::SayItService;
use crate::core::IpcError;
use crate::mistakes::domain::practice::InputKind;

#[tauri::command]
pub async fn next_say_it_prompt(
    service: tauri::State<'_, SayItService>,
    phrase: Option<String>,
) -> Result<Option<SayItPrompt>, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.next(phrase.as_deref()))
        .await
        .map_err(IpcError::task_failed("Could not write a sentence."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn answer_say_it_prompt(
    service: tauri::State<'_, SayItService>,
    prompt_id: u64,
    answer: String,
    input: InputKind,
) -> Result<SayItCheck, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.answer(prompt_id, &answer, input))
        .await
        .map_err(IpcError::task_failed("Could not check your sentence."))?
        .map_err(IpcError::from)
}
