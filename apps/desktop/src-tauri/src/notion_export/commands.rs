use super::domain::NotionStatus;
use super::error::NotionError;
use super::NotionService;
use crate::core::IpcError;

async fn on_blocking_thread<T: Send + 'static>(
    service: tauri::State<'_, NotionService>,
    failure: &'static str,
    work: impl FnOnce(NotionService) -> Result<T, NotionError> + Send + 'static,
) -> Result<T, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || work(service))
        .await
        .map_err(IpcError::task_failed(failure))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn get_notion_status(
    service: tauri::State<'_, NotionService>,
) -> Result<NotionStatus, IpcError> {
    on_blocking_thread(service, "Could not read the Notion status.", |service| {
        service.status()
    })
    .await
}

#[tauri::command]
pub async fn connect_notion(
    service: tauri::State<'_, NotionService>,
    token: String,
) -> Result<(), IpcError> {
    on_blocking_thread(service, "Could not connect Notion.", move |service| {
        service.connect(&token)
    })
    .await
}

#[tauri::command]
pub async fn disconnect_notion(service: tauri::State<'_, NotionService>) -> Result<(), IpcError> {
    on_blocking_thread(service, "Could not disconnect Notion.", |service| {
        service.disconnect()
    })
    .await
}

#[tauri::command]
pub async fn sync_notion_now(service: tauri::State<'_, NotionService>) -> Result<(), IpcError> {
    on_blocking_thread(service, "Could not start the Notion sync.", |service| {
        service.request_sync()
    })
    .await
}
