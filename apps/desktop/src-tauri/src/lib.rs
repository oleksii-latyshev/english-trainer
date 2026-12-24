mod ai_settings;
mod api_usage;
mod check_in;
mod claude_login;
mod conversation;
mod core;
mod crutches;
mod daily_phrases;
mod diagnostics;
mod dock_icon;
mod eva_growth;
mod gemini_key;
mod learning;
mod lesson;
mod mistakes;
mod model_answer;
mod notion_export;
mod persistence;
mod personal_profile;
mod phrase_drill;
mod platform;
mod progress;
mod providers;
mod retelling;
mod say_better;
mod setup;
mod speaking_activity;
mod speech_recognition;
mod system_permissions;
mod translation;
mod translation_settings;
mod voice;
mod word_capture;
mod work_writing;

pub use conversation::ports::ReplyEngine;
pub use conversation::{
    FinishedPracticeSession, InputSource, PracticeMode, PracticePhase, PracticeSession,
    SessionStore, StartPracticeOptions,
};
pub use providers::{ConversationContext, ConversationTurn, ProviderError};

use tauri::Manager;

#[cfg(target_os = "macos")]
const NATURAL_VOICE_RESOURCE: &str = "binaries/natural-voice";
#[cfg(not(target_os = "macos"))]
const NATURAL_VOICE_RESOURCE: &str = "natural-voice";

fn apple_helper_binary(app: &tauri::App, name: &str) -> Option<std::path::PathBuf> {
    if cfg!(not(target_os = "macos")) {
        return None;
    }
    app.path()
        .resource_dir()
        .ok()
        .map(|path| path.join("binaries").join(name))
}

fn apple_binary(app: &tauri::App) -> Option<std::path::PathBuf> {
    apple_helper_binary(app, "apple-conversation")
}

fn apple_translation_binary(app: &tauri::App) -> Option<std::path::PathBuf> {
    apple_helper_binary(app, "apple-translation")
}

fn translation_service(
    app: &tauri::App,
    sessions: conversation::SessionStore,
) -> translation::TranslationService {
    let apple = translation::TranslationService::new(apple_translation_binary(app));
    if cfg!(target_os = "macos") {
        return apple;
    }
    apple.with_cloud(translation::CloudTranslation::new(
        translation::SessionTranslationCache::new(sessions),
        translation::GeminiTranslator,
        translation::ClaudeTranslator,
    ))
}

fn warm_up_translation(
    translation: translation::TranslationService,
    sessions: conversation::SessionStore,
) {
    std::thread::spawn(move || {
        if let Ok(settings) = sessions.translation_settings() {
            translation.warm_up(&settings.native_language);
        }
    });
}

#[tauri::command]
fn set_dock_icon(
    app: tauri::AppHandle,
    icon: dock_icon::DockIcon,
    stage: Option<u8>,
) -> Result<(), core::IpcError> {
    dock_icon::apply(&app, icon, stage).map_err(|_| {
        core::IpcError::new(
            core::IpcErrorCode::ProcessFailed,
            "Could not change the Dock icon. Please retry.",
        )
    })
}

fn install_say_it(
    app: &tauri::App,
    sessions: &conversation::SessionStore,
    learning: learning::LearningService,
) {
    let service = check_in::say_it::SayItService::new(
        check_in::say_it::SayItPorts {
            context: std::sync::Arc::new(check_in::say_it::infra::SessionLearner::new(
                sessions.clone(),
            )),
            targets: std::sync::Arc::new(check_in::say_it::infra::MemoryAndMistakeTargets::new(
                learning.clone(),
                sessions.clone(),
            )),
            store: std::sync::Arc::new(check_in::say_it::infra::SessionPromptStore::new(
                sessions.clone(),
            )),
            writer: std::sync::Arc::new(check_in::say_it::infra::ClaudeSentenceWriter),
            reviewer: std::sync::Arc::new(check_in::say_it::infra::LearningReviewer::new(learning)),
        },
        check_in::say_it::spawn_refill_thread,
        learning::now_ms,
    );
    service.refill_in_background();
    app.manage(service);
}

fn install_notion_export(
    app: &tauri::App,
    app_data: &std::path::Path,
    sessions: conversation::SessionStore,
) -> Result<(), Box<dyn std::error::Error>> {
    let service = notion_export::NotionService::new(
        std::sync::Arc::new(notion_export::HttpNotionApi::new()),
        std::sync::Arc::new(notion_export::EncryptedTokenStore::in_folder(app_data)),
        std::sync::Arc::new(notion_export::SessionExportStore::new(sessions)),
        std::sync::Arc::new(notion_export::SystemClock),
    );
    service.start()?;
    app.manage(service);
    Ok(())
}

fn install_check_ins(
    app: &tauri::App,
    app_data: &std::path::Path,
    sessions: &conversation::SessionStore,
    learning: learning::LearningService,
    lessons_due: std::sync::Arc<dyn Fn() + Send + Sync>,
) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "macos")]
    let (signals, nudger, widget): (
        std::sync::Arc<dyn check_in::ports::SignalsProbe>,
        std::sync::Arc<dyn check_in::ports::Nudger>,
        std::sync::Arc<dyn check_in::ports::WidgetShelf>,
    ) = {
        let handle = app.handle().clone();
        (
            std::sync::Arc::new(check_in::infra::MacSignals),
            std::sync::Arc::new(check_in::infra::ChoosingNudger::new(
                std::sync::Arc::new(check_in::infra::NotificationNudger::new(move |waiting| {
                    check_in::infra::panel::mark_nudge(&handle, waiting)
                })),
                std::sync::Arc::new(check_in::infra::card::CardWindowNudger::new(
                    app.handle().clone(),
                )),
            )),
            std::sync::Arc::new(check_in::infra::WidgetFile::new(app_data.join("widget"))),
        )
    };
    #[cfg(not(target_os = "macos"))]
    let (signals, nudger, widget) = (
        std::sync::Arc::new(check_in::infra::NoNudges),
        std::sync::Arc::new(check_in::infra::NoNudges),
        std::sync::Arc::new(check_in::infra::NoNudges),
    );
    let service = check_in::CheckInService::new(check_in::CheckInPorts {
        store: std::sync::Arc::new(check_in::infra::FileCheckInStore::new(
            app_data.join("check-ins.json"),
        )),
        clock: std::sync::Arc::new(check_in::infra::SystemLocalClock),
        signals,
        nudger,
        memory: std::sync::Arc::new(check_in::infra::LearningMemory::new(learning)),
        today: std::sync::Arc::new(check_in::infra::LessonPhrases::new(app.handle().clone())),
        focus: std::sync::Arc::new(check_in::infra::SessionFocus::new(sessions.clone())),
        widget,
        coach: std::sync::Arc::new(check_in::infra::ClaudeSelfTalkCoach),
        review: std::sync::Arc::new(check_in::infra::SessionReviewShelf::new(
            sessions.clone(),
            lessons_due,
        )),
    });
    #[cfg(target_os = "macos")]
    {
        check_in::infra::panel::install(app.handle())?;
        check_in::infra::card::install(app.handle())?;
        let handle = app.handle().clone();
        check_in::infra::listen_for_nudge_clicks(move || {
            check_in::infra::panel::show_panel(&handle)
        });
    }
    check_in::infra::start_scheduler(service.clone())?;
    app.manage(service);
    Ok(())
}

fn install_word_capture(
    app: &tauri::App,
    app_data: &std::path::Path,
    learning: learning::LearningService,
) -> Result<(), Box<dyn std::error::Error>> {
    let store = std::sync::Arc::new(word_capture::infra::FileSettingsStore::new(
        app_data.join("word-capture.json"),
    ));
    let phrases = std::sync::Arc::new(word_capture::infra::LearningPhraseBook::new(learning));
    #[cfg(target_os = "macos")]
    let ports = {
        word_capture::infra::panel::install(app.handle())?;
        word_capture::WordCapturePorts {
            store,
            selection: std::sync::Arc::new(word_capture::infra::AccessibilitySelection),
            hotkey: std::sync::Arc::new(word_capture::infra::GlobalHotkey::new(
                app.handle().clone(),
            )),
            panel: std::sync::Arc::new(word_capture::infra::WindowPanel::new(app.handle().clone())),
            phrases,
        }
    };
    #[cfg(not(target_os = "macos"))]
    let ports = word_capture::WordCapturePorts {
        store,
        selection: std::sync::Arc::new(word_capture::infra::Unsupported),
        hotkey: std::sync::Arc::new(word_capture::infra::Unsupported),
        panel: std::sync::Arc::new(word_capture::infra::Unsupported),
        phrases,
    };
    let service = word_capture::WordCaptureService::new(ports);
    if let Err(error) = service.start() {
        diagnostics::log(
            "word-capture",
            format_args!("Could not turn on the word shortcut: {error}"),
        );
    }
    app.manage(service);
    Ok(())
}

#[cfg(target_os = "macos")]
fn word_capture_shortcuts() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state() != tauri_plugin_global_shortcut::ShortcutState::Released {
                return;
            }
            if let Some(service) = app.try_state::<word_capture::WordCaptureService>() {
                let service = service.inner().clone();
                std::thread::spawn(move || service.capture());
            }
        })
        .build()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[allow(
    clippy::expect_used,
    reason = "the app cannot start when the Tauri builder fails, so aborting is the only outcome"
)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.plugin(word_capture_shortcuts());
    builder
        .setup(|app| {
            if let Ok(log_folder) = app.path().app_log_dir() {
                let diagnostics = diagnostics::Diagnostics::new(
                    diagnostics::FileLogStore::in_folder(&log_folder),
                );
                diagnostics::install(diagnostics.clone());
                app.manage(diagnostics);
            }
            let app_data = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data)?;
            let key_service =
                gemini_key::KeyService::new(gemini_key::EncryptedFileStore::in_folder(&app_data));
            gemini_key::install(key_service.clone());
            app.manage(key_service);
            app.manage(claude_login::LoginService::new(
                claude_login::CliStatusReader,
            ));
            let apple_helper = providers::AppleHelper::new(apple_binary(app));
            let database_path = app_data.join("english-trainer.sqlite3");
            let sessions = conversation::SessionStore::open(&database_path).map_err(|error| {
                std::io::Error::other(format!(
                    "Could not initialize local practice history at {}: {error}",
                    database_path.display()
                ))
            })?;
            let lesson_store =
                std::sync::Arc::new(mistakes::SessionMistakeStore::new(sessions.clone()));
            let lessons = mistakes::LessonQueue::start(
                mistakes::LessonWorker::new(
                    lesson_store.clone(),
                    std::sync::Arc::new(mistakes::AgyLessonProvider),
                    std::sync::Arc::new(mistakes::TauriMistakesNotifier::new(app.handle().clone())),
                    std::sync::Arc::new(mistakes::SystemClock),
                ),
                mistakes::QUOTA_PAUSE,
            )
            .map_err(|error| {
                diagnostics::log(
                    "startup",
                    format_args!("Could not start the lesson worker thread: {error}"),
                );
                std::io::Error::other("Could not start mistake lessons. Restart the app.")
            })?;
            app.manage(mistakes::PracticeService::new(
                lesson_store.clone(),
                std::sync::Arc::new(mistakes::AgyAnswerChecker),
                std::sync::Arc::new(mistakes::TauriMistakesNotifier::new(app.handle().clone())),
                std::sync::Arc::new(mistakes::SystemClock),
            ));
            app.manage(mistakes::SelfFixService::new(
                lesson_store.clone(),
                std::sync::Arc::new(mistakes::TauriMistakesNotifier::new(app.handle().clone())),
                std::sync::Arc::new(mistakes::SystemClock),
            ));
            let fix_yesterday = mistakes::FixYesterdayService::new(
                lesson_store.clone(),
                std::sync::Arc::new(mistakes::AgyAnswerChecker),
                std::sync::Arc::new(mistakes::TauriMistakesNotifier::new(app.handle().clone())),
                std::sync::Arc::new(mistakes::SystemClock),
            );
            app.manage(fix_yesterday.clone());
            let lock_in = mistakes::LockInService::new(
                lesson_store.clone(),
                std::sync::Arc::new(mistakes::TauriMistakesNotifier::new(app.handle().clone())),
                std::sync::Arc::new(mistakes::SystemClock),
            );
            app.manage(lock_in.clone());
            app.manage(mistakes::MistakesService::new(
                lesson_store,
                lessons.kicker(),
                std::sync::Arc::new(mistakes::SystemClock),
            ));
            app.manage(say_better::SayBetterService::new(
                std::sync::Arc::new(say_better::SessionReviewStore::new(sessions.clone())),
                std::sync::Arc::new(say_better::SystemClock),
            ));
            install_notion_export(app, &app_data, sessions.clone())?;
            let lesson_kick = lessons.kicker();
            let self_talk_lesson_kick = lessons.kicker();
            app.manage(lessons);
            let crutch_service = crutches::CrutchService::new(
                std::sync::Arc::new(crutches::SessionCrutchStore::new(sessions.clone())),
                std::sync::Arc::new(crutches::ClaudeCrutchJudge),
                learning::now_ms,
            );
            app.manage(crutch_service.clone());
            let crutch_service_for_phrases = crutch_service.clone();
            let crutch_handle = app.handle().clone();
            let crutch_queue = crutches::CrutchQueue::start(crutch_service, move |session_id| {
                conversation::infra::events::announce_coaching_update(&crutch_handle, session_id)
            })
            .map_err(|error| {
                diagnostics::log(
                    "startup",
                    format_args!("Could not start the crutch phrase worker thread: {error}"),
                );
                std::io::Error::other("Could not start phrase of the week. Restart the app.")
            })?;
            let crutch_kick = crutch_queue.kicker();
            app.manage(crutch_queue);
            let translation = translation_service(app, sessions.clone());
            let drill_store =
                std::sync::Arc::new(phrase_drill::SessionDrillStore::new(sessions.clone()));
            let drills = phrase_drill::DrillQueue::start(
                phrase_drill::DrillWorker::new(
                    drill_store.clone(),
                    std::sync::Arc::new(phrase_drill::BackgroundDrillProvider),
                    std::sync::Arc::new(phrase_drill::TauriDrillNotifier::new(
                        app.handle().clone(),
                    )),
                    std::sync::Arc::new(phrase_drill::SystemClock),
                ),
                mistakes::QUOTA_PAUSE,
            )
            .map_err(|error| {
                diagnostics::log(
                    "startup",
                    format_args!("Could not start the phrase drill worker thread: {error}"),
                );
                std::io::Error::other("Could not start phrase drills. Restart the app.")
            })?;
            app.manage(phrase_drill::DrillService::new(
                drill_store,
                drills.kicker(),
                std::sync::Arc::new(phrase_drill::TauriDrillNotifier::new(app.handle().clone())),
                std::sync::Arc::new(phrase_drill::SystemClock),
                std::sync::Arc::new(phrase_drill::NativePhraseTranslator::new(
                    sessions.clone(),
                    translation.clone(),
                )),
            ));
            let drill_kick = drills.kicker();
            app.manage(drills);
            let handle = app.handle().clone();
            let coaching_events = conversation::infra::events::coaching_notifier(handle);
            app.manage(
                conversation::CoachingQueue::start(
                    sessions.clone(),
                    providers::coach_answers,
                    conversation::IDLE_FLUSH,
                    conversation::QUOTA_PAUSE,
                    move |event| {
                        coaching_events(event);
                        lesson_kick.kick();
                        crutch_kick.kick();
                        drill_kick.kick();
                    },
                )
                .map_err(|error| {
                    diagnostics::log(
                        "startup",
                        format_args!("Could not start the coaching worker thread: {error}"),
                    );
                    std::io::Error::other("Could not start answer coaching. Restart the app.")
                })?,
            );
            app.manage(ai_settings::AiSettingsService::new(
                ai_settings::SessionSettingsStore::new(sessions.clone()),
                ai_settings::AppleProviderWarmup::new(apple_helper.clone()),
            ));
            let usage_service = api_usage::ApiUsageService::new(api_usage::SessionUsageStore::new(
                sessions.clone(),
            ));
            api_usage::start_recording(usage_service.clone());
            app.manage(usage_service);
            let learning_service = learning::LearningService::new(
                learning::SessionLearningStore::new(sessions.clone()),
            );
            app.manage(learning_service.clone());
            app.manage(learning::MemoryTranslations::new(
                learning::SessionLearningStore::new(sessions.clone()),
                learning::NativeCardTranslator::new(sessions.clone(), translation.clone()),
                learning::spawn_translation_thread,
                learning::memory_translated_notifier(app.handle().clone()),
            ));
            install_check_ins(
                app,
                &app_data,
                &sessions,
                learning_service.clone(),
                std::sync::Arc::new(move || self_talk_lesson_kick.kick()),
            )?;
            install_say_it(app, &sessions, learning_service.clone());
            install_word_capture(app, &app_data, learning_service.clone())?;
            app.manage(learning::ReviewService::new(
                learning::SessionLearningStore::new(sessions.clone()),
            ));
            let usage_handle = app.handle().clone();
            let usage_review = learning::UsageReviewService::new(
                learning::SessionLearningStore::new(sessions.clone()),
            );
            let usage_queue = learning::UsageReviewQueue::start(
                learning::UsageReviewWorker::new(
                    usage_review.clone(),
                    providers::review_usage_batch,
                    learning::RETRY_DELAY,
                    learning::QUOTA_PAUSE,
                ),
                move |session_id| {
                    conversation::infra::events::announce_coaching_update(&usage_handle, session_id)
                },
            )
            .map_err(|error| {
                diagnostics::log(
                    "startup",
                    format_args!("Could not start the usage review worker thread: {error}"),
                );
                std::io::Error::other("Could not start the learning use review. Restart the app.")
            })?;
            usage_queue.resume(&usage_review, learning::now_ms());
            app.manage(usage_queue);
            app.manage(speaking_activity::SpeakingActivityService::new(
                speaking_activity::SessionActivityStore::new(sessions.clone()),
            ));
            let progress_service = progress::ProgressService::new(
                progress::SessionProgressStore::new(sessions.clone()),
            );
            app.manage(progress_service.clone());
            let retelling_service = retelling::RetellingService::new(
                retelling::SessionRetellStore::new(sessions.clone()),
            );
            app.manage(retelling_service.clone());
            let daily_phrases = daily_phrases::DailyPhrasesService::new(
                std::sync::Arc::new(daily_phrases::SessionPhraseStore::new(sessions.clone())),
                std::sync::Arc::new(daily_phrases::ContextPhraseSources::new(
                    sessions.clone(),
                    mistakes::SessionMistakeStore::new(sessions.clone()),
                    crutch_service_for_phrases,
                )),
                std::sync::Arc::new(daily_phrases::LearningPhraseBook::new(
                    learning_service.clone(),
                )),
                std::sync::Arc::new(daily_phrases::NativeBuildTranslator::new(
                    sessions.clone(),
                    translation.clone(),
                )),
                daily_phrases::spawn_translation_thread,
                learning::now_ms,
            );
            app.manage(daily_phrases.clone());
            app.manage(model_answer::ModelAnswerService::new(
                model_answer::SessionAnswerStore::new(sessions.clone()),
                model_answer::DailyPhraseSource::new(daily_phrases.clone()),
                model_answer::BackgroundAnswerWriter,
                model_answer::spawn_thread,
            ));
            app.manage(lesson::LessonService::new(
                lesson::SessionLessonStore::new(sessions.clone()),
                lesson::ContextSources::new(
                    sessions.clone(),
                    progress_service,
                    retelling_service,
                    fix_yesterday,
                    lock_in,
                    daily_phrases,
                ),
            ));
            app.manage(work_writing::WorkWritingService::new(
                work_writing::SessionWorkStore::new(sessions.clone()),
                work_writing::ClaudeFeedbackModel,
            ));
            app.manage(eva_growth::EvaGrowthService::new(
                eva_growth::SessionGrowthStore::new(sessions.clone()),
            ));
            app.manage(personal_profile::PersonalProfileService::new(
                personal_profile::SessionProfileStore::new(sessions.clone()),
            ));
            app.manage(translation_settings::TranslationSettingsService::new(
                translation_settings::SessionLanguageStore::new(sessions.clone()),
                translation_settings::AppleLanguageAvailability::new(translation.clone()),
            ));
            warm_up_translation(translation.clone(), sessions.clone());
            app.manage(translation);
            let speech_store = std::sync::Arc::new(speech_recognition::SessionSpeechStore::new(
                sessions.clone(),
            ));
            app.manage(speech_recognition::SpeechRecognitionService::new(
                speech_recognition::SpeechRecognitionPorts {
                    engine: std::sync::Arc::new(speech_recognition::WhisperEngine::new(Some(
                        app_data.join("whisper-server.pid"),
                    ))),
                    one_off: std::sync::Arc::new(speech_recognition::CliTranscriber),
                    settings: speech_store.clone(),
                    glossary: speech_store.clone(),
                    conversation: speech_store,
                    models: std::sync::Arc::new(speech_recognition::ModelFiles::new(
                        app_data.clone(),
                    )),
                    downloader: std::sync::Arc::new(speech_recognition::ModelDownloadFiles::new(
                        app_data.clone(),
                    )),
                    recordings: std::sync::Arc::new(speech_recognition::KeptRecordingFiles::new(
                        app_data.clone(),
                    )),
                    speech_check: std::sync::Arc::new(speech_recognition::SpeechCheckFiles::new(
                        &app_data,
                    )),
                },
            ));
            app.manage(sessions);
            app.manage(apple_helper);
            let voice_directory = app
                .path()
                .resource_dir()
                .ok()
                .map(|p| p.join(NATURAL_VOICE_RESOURCE));
            app.manage(voice::VoiceService::new(voice::SupertonicEngine::new(
                voice_directory,
                voice::model_directory(&app_data),
            )));
            app.manage(voice::VoiceModelService::new(voice::VoiceModelFiles::new(
                app_data.clone(),
            )));
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            diagnostics::commands::record_diagnostic_event,
            notion_export::commands::get_notion_status,
            notion_export::commands::connect_notion,
            notion_export::commands::disconnect_notion,
            notion_export::commands::sync_notion_now,
            voice::commands::prewarm_natural_voice,
            voice::commands::synthesize_natural_voice,
            voice::commands::get_voice_model_offer,
            voice::commands::download_voice_model,
            voice::commands::cancel_voice_model_download,
            speech_recognition::commands::transcribe_audio,
            speech_recognition::commands::transcribe_partial,
            speech_recognition::commands::transcribe_rescue,
            speech_recognition::commands::get_speech_settings,
            speech_recognition::commands::save_speech_model,
            speech_recognition::commands::save_live_transcript,
            speech_recognition::commands::warm_speech_engine,
            speech_recognition::commands::get_speech_engine_status,
            speech_recognition::commands::save_keep_raw_audio,
            speech_recognition::commands::list_speech_models,
            speech_recognition::commands::get_glossary,
            speech_recognition::commands::save_glossary,
            speech_recognition::commands::get_kept_recordings,
            speech_recognition::commands::delete_kept_recordings,
            speech_recognition::commands::get_speech_check,
            speech_recognition::commands::save_speech_check_recording,
            speech_recognition::commands::delete_speech_check_recordings,
            speech_recognition::commands::run_speech_check,
            speech_recognition::commands::get_speech_model_offer,
            speech_recognition::commands::download_speech_model,
            speech_recognition::commands::cancel_speech_model_download,
            translation_settings::commands::get_translation_settings,
            translation_settings::commands::save_translation_settings,
            translation_settings::commands::get_translation_status,
            translation_settings::commands::prepare_translation_languages,
            translation::commands::translate_text,
            translation::commands::explain_text,
            platform::commands::get_platform,
            setup::commands::get_setup_diagnostics,
            ai_settings::commands::get_ai_settings,
            set_dock_icon,
            api_usage::commands::get_api_usage,
            speaking_activity::commands::get_speaking_activity,
            eva_growth::commands::get_eva_growth,
            lesson::commands::get_lesson,
            lesson::commands::start_lesson,
            lesson::commands::complete_lesson_step,
            lesson::commands::skip_lesson_step,
            model_answer::commands::prepare_model_answer,
            model_answer::commands::get_model_answer,
            model_answer::commands::check_shadow_take,
            model_answer::commands::check_shadow_chunk,
            model_answer::commands::check_phrase_gap,
            progress::commands::get_progress,
            progress::commands::set_pace_target,
            retelling::commands::get_retell_prompt,
            retelling::commands::finish_retelling,
            retelling::commands::review_retell_round,
            work_writing::commands::get_work_situation,
            work_writing::commands::check_work_message,
            work_writing::commands::check_work_spoken_part,
            mistakes::commands::list_mistake_groups,
            mistakes::commands::get_mistake,
            mistakes::commands::get_rule_card,
            mistakes::commands::archive_mistake,
            mistakes::commands::retry_mistake_lesson,
            mistakes::commands::start_mistake_run,
            mistakes::commands::get_mistake_run,
            mistakes::commands::answer_mistake_step,
            mistakes::commands::check_mistake_answer,
            mistakes::commands::retry_mistake_check,
            mistakes::commands::finish_mistake_run,
            crutches::commands::get_crutch_card,
            crutches::commands::get_connector_card,
            crutches::commands::get_answer_shape,
            mistakes::commands::get_lock_in,
            mistakes::commands::start_lock_in,
            mistakes::commands::answer_lock_in,
            mistakes::commands::show_lock_in_answer,
            mistakes::commands::start_fix_yesterday,
            mistakes::commands::answer_fix_yesterday,
            mistakes::commands::say_fix_yesterday,
            daily_phrases::commands::start_daily_phrases,
            daily_phrases::commands::answer_daily_phrase,
            daily_phrases::commands::answer_earlier_phrase,
            daily_phrases::commands::get_today_phrases,
            mistakes::commands::get_debrief_self_fix,
            mistakes::commands::answer_debrief_self_fix,
            say_better::commands::get_say_better_overview,
            say_better::commands::start_say_better_run,
            say_better::commands::answer_say_better_card,
            phrase_drill::commands::start_phrase_drill,
            phrase_drill::commands::answer_phrase_drill,
            phrase_drill::commands::retry_phrase_drill,
            phrase_drill::commands::translate_phrase_drill_item,
            ai_settings::commands::save_ai_settings,
            ai_settings::commands::prewarm_conversation_provider,
            claude_login::commands::get_claude_login,
            system_permissions::commands::get_system_permissions,
            gemini_key::commands::get_gemini_key_status,
            gemini_key::commands::save_gemini_api_key,
            gemini_key::commands::delete_gemini_api_key,
            conversation::commands::generate_follow_up,
            conversation::commands::retry_practice_turn,
            conversation::commands::start_practice_session,
            conversation::commands::start_mistake_practice,
            conversation::commands::set_practice_clock,
            conversation::commands::transition_practice_phase,
            personal_profile::commands::get_personal_profile,
            personal_profile::commands::save_personal_profile,
            conversation::commands::send_practice_turn,
            conversation::commands::cancel_practice_reply,
            conversation::commands::get_practice_dialogue,
            conversation::commands::finish_practice_session,
            conversation::commands::get_session_wrapup,
            conversation::commands::list_finished_sessions,
            conversation::commands::retry_answer_coaching,
            conversation::commands::get_daily_recall_plan,
            conversation::commands::submit_daily_recall,
            conversation::commands::get_active_practice_session,
            conversation::commands::prefetch_answer_plan,
            conversation::commands::rescue_answer,
            conversation::commands::record_answer_help_used,
            learning::commands::save_phrase_card,
            learning::commands::delete_phrase_card,
            learning::commands::delete_mistake,
            learning::commands::archive_learning_item,
            learning::commands::get_learning_memory,
            learning::commands::view_learning_memory,
            learning::review_commands::start_memory_review,
            learning::review_commands::start_item_review,
            learning::review_commands::get_memory_review,
            learning::review_commands::prepare_review_material,
            learning::review_commands::get_review_material,
            learning::review_commands::reveal_review_phrase,
            learning::review_commands::submit_memory_recall,
            learning::review_commands::skip_memory_review_item,
            learning::review_commands::finish_memory_review,
            learning::commands::get_memory_usage_evidence,
            check_in::commands::get_check_in_overview,
            check_in::commands::save_check_in_settings,
            check_in::commands::snooze_check_ins,
            check_in::commands::resume_check_ins,
            check_in::commands::fit_check_in_panel,
            check_in::commands::finish_check_in,
            check_in::commands::try_construction,
            check_in::commands::self_talk_check_in,
            check_in::say_it::commands::next_say_it_prompt,
            check_in::say_it::commands::answer_say_it_prompt,
            check_in::commands::hide_check_in_panel,
            check_in::commands::put_off_check_in,
            check_in::commands::ignore_check_in,
            check_in::commands::fit_check_in_card,
            check_in::commands::dismiss_check_in_card,
            check_in::commands::take_check_in_card_keyboard,
            check_in::commands::open_in_main_window,
            word_capture::commands::get_word_capture_overview,
            word_capture::commands::save_word_capture_settings,
            word_capture::commands::request_word_capture_access,
            word_capture::commands::current_word_capture,
            word_capture::commands::save_captured_word,
            word_capture::commands::hide_word_capture_panel,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } = event
            {
                check_in::infra::panel::reopen_main_window(app);
            }
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls } = &event {
                for url in urls {
                    check_in::infra::panel::open_link(app, url);
                }
            }
            if let tauri::RunEvent::Exit = event {
                if let Some(sessions) = app.try_state::<conversation::SessionStore>() {
                    if let Err(error) = sessions.checkpoint_on_exit() {
                        diagnostics::log(
                            "shutdown",
                            format_args!(
                                "Could not checkpoint the practice session clock on exit: {error:?}"
                            ),
                        );
                    }
                }
                if let Some(speech) =
                    app.try_state::<speech_recognition::SpeechRecognitionService>()
                {
                    speech.shutdown();
                }
            }
        });
}
