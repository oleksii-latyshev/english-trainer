use super::domain::fix_yesterday::FixYesterdayView;
use super::domain::lock_in_view::{LockInAnswered, LockInOffer, LockInView};
use super::domain::practice::{ExerciseView, InputKind, RunKind, RunView};
use super::domain::rules::RuleKey;
use super::domain::self_fix::DebriefSelfFix;
use super::domain::view::{MistakeDetail, MistakeGroups, RuleCardView};
use super::{FixYesterdayService, LockInService, MistakesService, PracticeService, SelfFixService};
use crate::core::IpcError;

#[tauri::command]
pub async fn list_mistake_groups(
    service: tauri::State<'_, MistakesService>,
) -> Result<MistakeGroups, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.groups())
        .await
        .map_err(IpcError::task_failed("Could not read your mistakes."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn get_mistake(
    service: tauri::State<'_, MistakesService>,
    id: u64,
) -> Result<MistakeDetail, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.mistake(id))
        .await
        .map_err(IpcError::task_failed("Could not read that mistake."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn get_rule_card(
    service: tauri::State<'_, MistakesService>,
    rule_key: RuleKey,
) -> Result<RuleCardView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.rule_card(rule_key))
        .await
        .map_err(IpcError::task_failed("Could not read that rule."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn archive_mistake(
    service: tauri::State<'_, MistakesService>,
    id: u64,
) -> Result<(), IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.archive(id))
        .await
        .map_err(IpcError::task_failed("Could not archive that mistake."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn retry_mistake_lesson(
    service: tauri::State<'_, MistakesService>,
    id: u64,
) -> Result<(), IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.retry_lesson(id))
        .await
        .map_err(IpcError::task_failed("Could not retry that lesson."))?
        .map_err(IpcError::from)
}

fn spawn_check(service: PracticeService, attempt_id: u64) {
    drop(tauri::async_runtime::spawn_blocking(move || {
        if let Err(error) = service.run_check(attempt_id) {
            crate::diagnostics::log(
                "mistakes",
                format_args!("Mistake check {attempt_id} did not finish: {error}"),
            );
        }
    }));
}

#[tauri::command]
pub async fn start_mistake_run(
    service: tauri::State<'_, PracticeService>,
    kind: RunKind,
    id: Option<u64>,
    rule_key: Option<RuleKey>,
) -> Result<RunView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service.start(PracticeService::target(kind, id, rule_key)?)
    })
    .await
    .map_err(IpcError::task_failed("Could not start the practice."))?
    .map_err(IpcError::from)
}

#[tauri::command]
pub async fn get_mistake_run(
    service: tauri::State<'_, PracticeService>,
    run_id: u64,
) -> Result<RunView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.run(run_id))
        .await
        .map_err(IpcError::task_failed("Could not read the practice."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn answer_mistake_step(
    service: tauri::State<'_, PracticeService>,
    run_id: u64,
    position: u32,
    answer: String,
    input: InputKind,
) -> Result<ExerciseView, IpcError> {
    let service = service.inner().clone();
    let background = service.clone();
    let answered = tauri::async_runtime::spawn_blocking(move || {
        service.answer(run_id, position, &answer, input)
    })
    .await
    .map_err(IpcError::task_failed("Could not save your answer."))?
    .map_err(IpcError::from)?;
    if let Some(attempt_id) = answered.check {
        spawn_check(background, attempt_id);
    }
    Ok(answered.exercise)
}

#[tauri::command]
pub async fn check_mistake_answer(
    service: tauri::State<'_, PracticeService>,
    run_id: u64,
    position: u32,
) -> Result<ExerciseView, IpcError> {
    let service = service.inner().clone();
    let background = service.clone();
    let answered =
        tauri::async_runtime::spawn_blocking(move || service.request_check(run_id, position))
            .await
            .map_err(IpcError::task_failed("Could not start the check."))?
            .map_err(IpcError::from)?;
    if let Some(attempt_id) = answered.check {
        spawn_check(background, attempt_id);
    }
    Ok(answered.exercise)
}

#[tauri::command]
pub async fn retry_mistake_check(
    service: tauri::State<'_, PracticeService>,
    attempt_id: u64,
) -> Result<(), IpcError> {
    let service = service.inner().clone();
    let background = service.clone();
    let id = tauri::async_runtime::spawn_blocking(move || service.retry_check(attempt_id))
        .await
        .map_err(IpcError::task_failed("Could not retry the check."))?
        .map_err(IpcError::from)?;
    if let Some(id) = id {
        spawn_check(background, id);
    }
    Ok(())
}

#[tauri::command]
pub async fn finish_mistake_run(
    service: tauri::State<'_, PracticeService>,
    run_id: u64,
) -> Result<RunView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.finish(run_id))
        .await
        .map_err(IpcError::task_failed("Could not finish the practice."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn get_lock_in(
    service: tauri::State<'_, LockInService>,
    session_id: u64,
) -> Result<Option<LockInOffer>, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.offer(session_id))
        .await
        .map_err(IpcError::task_failed("Could not read the lock-in."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn start_lock_in(
    service: tauri::State<'_, LockInService>,
    session_id: u64,
) -> Result<LockInView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.start(session_id))
        .await
        .map_err(IpcError::task_failed("Could not start the lock-in."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn answer_lock_in(
    service: tauri::State<'_, LockInService>,
    lock_in_id: u64,
    answer: String,
    input: InputKind,
) -> Result<LockInAnswered, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.answer(lock_in_id, &answer, input))
        .await
        .map_err(IpcError::task_failed("Could not save your answer."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn show_lock_in_answer(
    service: tauri::State<'_, LockInService>,
    lock_in_id: u64,
) -> Result<LockInAnswered, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.show(lock_in_id))
        .await
        .map_err(IpcError::task_failed("Could not show the answer."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn get_debrief_self_fix(
    service: tauri::State<'_, SelfFixService>,
    session_id: u64,
    sequence: u32,
) -> Result<Option<DebriefSelfFix>, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.get(session_id, i64::from(sequence)))
        .await
        .map_err(IpcError::task_failed("Could not read the fix-it step."))?
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn answer_debrief_self_fix(
    service: tauri::State<'_, SelfFixService>,
    session_id: u64,
    sequence: u32,
    answer: Option<String>,
    input: InputKind,
) -> Result<Option<DebriefSelfFix>, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service.answer(session_id, i64::from(sequence), answer.as_deref(), input)
    })
    .await
    .map_err(IpcError::task_failed("Could not save your answer."))?
    .map_err(IpcError::from)
}

fn spawn_fix_checks(service: FixYesterdayService) {
    drop(tauri::async_runtime::spawn_blocking(move || {
        if let Err(error) = service.settle_checks() {
            crate::diagnostics::log(
                "mistakes",
                format_args!("A Fix yesterday check did not finish: {error}"),
            );
        }
    }));
}

#[tauri::command]
pub async fn start_fix_yesterday(
    service: tauri::State<'_, FixYesterdayService>,
) -> Result<FixYesterdayView, IpcError> {
    let service = service.inner().clone();
    let background = service.clone();
    let view = tauri::async_runtime::spawn_blocking(move || service.start())
        .await
        .map_err(IpcError::task_failed("Could not open Fix yesterday."))?
        .map_err(IpcError::from)?;
    spawn_fix_checks(background);
    Ok(view)
}

#[tauri::command]
pub async fn answer_fix_yesterday(
    service: tauri::State<'_, FixYesterdayService>,
    position: u32,
    answer: Option<String>,
    input: InputKind,
) -> Result<FixYesterdayView, IpcError> {
    let service = service.inner().clone();
    let background = service.clone();
    let view = tauri::async_runtime::spawn_blocking(move || {
        service.answer(position, answer.as_deref(), input)
    })
    .await
    .map_err(IpcError::task_failed("Could not save your answer."))?
    .map_err(IpcError::from)?;
    spawn_fix_checks(background);
    Ok(view)
}

#[tauri::command]
pub async fn say_fix_yesterday(
    service: tauri::State<'_, FixYesterdayService>,
    position: u32,
    transcript: Option<String>,
) -> Result<FixYesterdayView, IpcError> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.say(position, transcript.as_deref()))
        .await
        .map_err(IpcError::task_failed("Could not save what you said."))?
        .map_err(IpcError::from)
}
