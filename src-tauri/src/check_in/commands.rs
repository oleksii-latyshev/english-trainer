use super::{
    domain::CheckInSettings,
    error::CheckInError,
    self_talk::SelfTalkResult,
    service::{CheckInOverview, ConstructionAttempt},
    CheckInService,
};
use crate::core::IpcError;

async fn run<T, F>(
    service: tauri::State<'_, CheckInService>,
    failure: &'static str,
    work: F,
) -> Result<T, IpcError>
where
    T: Send + 'static,
    F: FnOnce(&CheckInService) -> Result<T, CheckInError> + Send + 'static,
{
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || work(&service))
        .await
        .map_err(IpcError::task_failed(failure))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn get_check_in_overview(
    service: tauri::State<'_, CheckInService>,
) -> Result<CheckInOverview, IpcError> {
    run(service, "Could not read check-ins.", |service| {
        service.overview()
    })
    .await
}

#[tauri::command]
pub async fn save_check_in_settings(
    service: tauri::State<'_, CheckInService>,
    settings: CheckInSettings,
) -> Result<CheckInSettings, IpcError> {
    run(
        service,
        "Could not save check-in settings.",
        move |service| service.save_settings(settings),
    )
    .await
}

#[tauri::command]
pub async fn snooze_check_ins(service: tauri::State<'_, CheckInService>) -> Result<(), IpcError> {
    run(service, "Could not snooze check-ins.", |service| {
        service.snooze()
    })
    .await
}

#[tauri::command]
pub async fn resume_check_ins(service: tauri::State<'_, CheckInService>) -> Result<(), IpcError> {
    run(service, "Could not resume check-ins.", |service| {
        service.resume()
    })
    .await
}

#[tauri::command]
pub async fn finish_check_in(service: tauri::State<'_, CheckInService>) -> Result<(), IpcError> {
    run(service, "Could not save the check-in.", |service| {
        service.practised()
    })
    .await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn try_construction(
    service: tauri::State<'_, CheckInService>,
    construction_id: String,
    sentence: String,
) -> Result<ConstructionAttempt, IpcError> {
    run(service, "Could not check your sentence.", move |service| {
        service.try_construction(&construction_id, &sentence)
    })
    .await
}

#[tauri::command]
pub async fn self_talk_check_in(
    service: tauri::State<'_, CheckInService>,
    transcript: String,
) -> Result<SelfTalkResult, IpcError> {
    run(
        service,
        "Could not look at your self-talk.",
        move |service| service.self_talk(&transcript),
    )
    .await
}

#[tauri::command]
pub async fn hide_check_in_panel(
    app: tauri::AppHandle,
    service: tauri::State<'_, CheckInService>,
) -> Result<(), IpcError> {
    #[cfg(target_os = "macos")]
    super::infra::panel::hide_panel(&app);
    #[cfg(not(target_os = "macos"))]
    let _ = app;
    run(service, "Could not put the check-in off.", |service| {
        service.put_off()
    })
    .await
}

#[tauri::command]
pub fn open_in_main_window(app: tauri::AppHandle, path: Option<String>) {
    #[cfg(target_os = "macos")]
    super::infra::panel::open_in_app(&app, path);
    #[cfg(not(target_os = "macos"))]
    let _ = (app, path);
}

#[tauri::command]
pub fn fit_check_in_panel(app: tauri::AppHandle, height: f64) {
    #[cfg(target_os = "macos")]
    super::infra::panel::fit_panel(&app, height);
    #[cfg(not(target_os = "macos"))]
    let _ = (app, height);
}

#[tauri::command]
pub async fn put_off_check_in(service: tauri::State<'_, CheckInService>) -> Result<(), IpcError> {
    run(service, "Could not put the check-in off.", |service| {
        service.put_off()
    })
    .await
}

#[tauri::command]
pub async fn ignore_check_in(service: tauri::State<'_, CheckInService>) -> Result<(), IpcError> {
    run(service, "Could not save the check-in.", |service| {
        service.ignore()
    })
    .await
}

#[tauri::command]
pub fn fit_check_in_card(app: tauri::AppHandle, height: f64) {
    #[cfg(target_os = "macos")]
    super::infra::card::fit_card(&app, height);
    #[cfg(not(target_os = "macos"))]
    let _ = (app, height);
}

#[tauri::command]
pub fn dismiss_check_in_card(app: tauri::AppHandle) {
    #[cfg(target_os = "macos")]
    super::infra::card::dismiss_card(&app);
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

#[tauri::command]
pub fn take_check_in_card_keyboard(app: tauri::AppHandle, wanted: bool) {
    #[cfg(target_os = "macos")]
    super::infra::card::take_keyboard(&app, wanted);
    #[cfg(not(target_os = "macos"))]
    let _ = (app, wanted);
}
