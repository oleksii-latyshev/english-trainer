use super::process::Running;
use crate::platform::executable_file_name;
use crate::voice::{
    domain::SynthesisRequest,
    error::{StartFailure, VoiceError},
    ports::SpeechEngine,
};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

const WARMUP_TEXT: &str = "Hi!";

#[derive(Clone, Copy)]
pub struct StartLimits {
    pub startup: Duration,
    pub warmup: Duration,
}

impl StartLimits {
    pub const FIRST_START: Self = Self {
        startup: Duration::from_secs(45),
        warmup: Duration::from_secs(30),
    };
}

#[derive(Clone)]
pub struct SupertonicEngine {
    directory: Option<PathBuf>,
    model: PathBuf,
    running: Arc<Mutex<Option<Running>>>,
    ready: Arc<AtomicBool>,
    limits: StartLimits,
    failure: Arc<Mutex<Option<String>>>,
}

impl SupertonicEngine {
    pub fn new(directory: Option<PathBuf>, model: PathBuf) -> Self {
        Self::with_limits(directory, model, StartLimits::FIRST_START)
    }

    pub fn with_limits(directory: Option<PathBuf>, model: PathBuf, limits: StartLimits) -> Self {
        Self {
            directory,
            model,
            limits,
            failure: Arc::new(Mutex::new(None)),
            running: Arc::new(Mutex::new(None)),
            ready: Arc::new(AtomicBool::new(false)),
        }
    }

    fn start(&self) -> Result<Running, StartFailure> {
        let directory = self
            .directory
            .as_ref()
            .filter(|path| path.join(executable_file_name("speech")).is_file())
            .ok_or(StartFailure::NotInstalled)?;
        if !self.model.is_dir() {
            return Err(StartFailure::ModelNotDownloaded);
        }
        let mut running = Running::spawn(directory, &self.model, self.limits.startup)?;
        let warmup =
            SynthesisRequest::new(WARMUP_TEXT, 0, 1.0).map_err(StartFailure::WarmupFailed)?;
        running
            .request(&warmup, self.limits.warmup)
            .map_err(StartFailure::WarmupFailed)?;
        Ok(running)
    }

    fn remember(&self, failure: Option<&StartFailure>) {
        let mut slot = self.failure.lock().unwrap_or_else(|p| p.into_inner());
        *slot = failure.map(ToString::to_string);
        if let Some(reason) = slot.as_deref() {
            eprintln!("natural voice failed to start: {reason}");
        }
    }

    fn discard(&self, slot: &mut Option<Running>) {
        self.ready.store(false, Ordering::Release);
        *slot = None;
    }
}

impl SpeechEngine for SupertonicEngine {
    fn prewarm(&self) -> Result<bool, VoiceError> {
        let mut slot = self.running.lock().unwrap_or_else(|p| p.into_inner());
        if self.ready.load(Ordering::Acquire) {
            return Ok(true);
        }
        match self.start() {
            Ok(running) => {
                *slot = Some(running);
                self.remember(None);
            }
            Err(failure @ (StartFailure::NotInstalled | StartFailure::ModelNotDownloaded)) => {
                self.remember(Some(&failure));
                return Ok(false);
            }
            Err(failure) => {
                self.remember(Some(&failure));
                return Err(failure.into_error());
            }
        }
        self.ready.store(true, Ordering::Release);
        Ok(true)
    }

    fn render(
        &self,
        request: &SynthesisRequest,
        deadline: Duration,
    ) -> Result<Vec<u8>, VoiceError> {
        let mut slot = self.running.try_lock().map_err(|_| VoiceError::Busy)?;
        let Some(running) = slot.as_mut() else {
            return Err(VoiceError::Unavailable);
        };
        let result = running.request(request, deadline);
        if result.is_err() {
            self.discard(&mut slot);
        }
        result
    }

    fn last_failure(&self) -> Option<String> {
        self.failure
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    fn fake_helper(stalls: bool) -> (SupertonicEngine, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        use std::sync::atomic::AtomicUsize;
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "english-trainer-voice-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        let tail = if stalls {
            "exec sleep 30"
        } else {
            "while [ $(dd bs=1 count=15 2>/dev/null | wc -c) -eq 15 ]; do wave; done"
        };
        let script = format!("#!/bin/sh\nwave() {{ printf '\\054\\000\\000\\000RIFF\\044\\000\\000\\000WAVEfmt \\020\\000\\000\\000\\001\\000\\001\\000\\200\\076\\000\\000\\000\\175\\000\\000\\002\\000\\020\\000data\\000\\000\\000\\000'; }}\nprintf TTS1\ndd bs=1 count=15 >/dev/null 2>/dev/null\nwave\n{tail}\n");
        let binary = path.join("speech");
        std::fs::write(&binary, script).unwrap();
        std::fs::set_permissions(binary, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::create_dir_all(path.join("model")).unwrap();
        (
            SupertonicEngine::new(Some(path.clone()), path.join("model")),
            path,
        )
    }

    #[cfg(unix)]
    fn scripted_engine(body: &str, limits: StartLimits) -> (SupertonicEngine, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        use std::sync::atomic::AtomicUsize;
        static NEXT_START: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "english-trainer-voice-start-{}-{}",
            std::process::id(),
            NEXT_START.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        let binary = path.join("speech");
        std::fs::write(&binary, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(binary, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::create_dir_all(path.join("model")).unwrap();
        (
            SupertonicEngine::with_limits(Some(path.clone()), path.join("model"), limits),
            path,
        )
    }

    #[cfg(unix)]
    fn short_limits() -> StartLimits {
        StartLimits {
            startup: Duration::from_millis(400),
            warmup: Duration::from_millis(400),
        }
    }

    #[test]
    fn the_first_start_gets_generous_limits_while_turns_keep_their_own_deadline() {
        assert!(StartLimits::FIRST_START.startup >= Duration::from_secs(30));
        assert!(StartLimits::FIRST_START.warmup >= Duration::from_secs(20));
    }

    #[cfg(unix)]
    #[test]
    fn a_helper_that_exits_while_loading_reports_its_code_and_stderr() {
        let (engine, path) =
            scripted_engine("echo 'cannot load model' >&2\nexit 3", short_limits());

        assert_eq!(engine.prewarm().unwrap_err(), VoiceError::ProcessFailed);

        let reason = engine.last_failure().unwrap();
        assert!(reason.contains("exit code 3"), "{reason}");
        assert!(reason.contains("cannot load model"), "{reason}");
        std::fs::remove_dir_all(path).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_helper_that_never_gets_ready_reports_a_startup_timeout() {
        let (engine, path) = scripted_engine("exec sleep 30", short_limits());

        assert_eq!(engine.prewarm().unwrap_err(), VoiceError::Timeout);

        assert!(engine
            .last_failure()
            .unwrap()
            .contains("did not finish loading"));
        std::fs::remove_dir_all(path).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_helper_that_loads_but_never_answers_the_warmup_reports_a_warmup_timeout() {
        let (engine, path) = scripted_engine("printf TTS1\nexec sleep 30", short_limits());

        assert_eq!(engine.prewarm().unwrap_err(), VoiceError::Timeout);

        assert!(engine
            .last_failure()
            .unwrap()
            .contains("first phrase took too long"));
        std::fs::remove_dir_all(path).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_helper_that_cannot_be_executed_reports_the_os_error() {
        let (engine, path) = scripted_engine("exit 0", short_limits());
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path.join("speech"), std::fs::Permissions::from_mode(0o600))
                .unwrap();
        }

        assert_eq!(engine.prewarm().unwrap_err(), VoiceError::ProcessFailed);

        assert!(engine.last_failure().unwrap().contains("OS error 13"));
        std::fs::remove_dir_all(path).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_helper_without_a_downloaded_model_is_not_installed_rather_than_failed() {
        let (engine, path) = fake_helper(false);
        std::fs::remove_dir(path.join("model")).unwrap();

        assert!(!engine.prewarm().unwrap());

        assert!(engine
            .last_failure()
            .unwrap()
            .contains("not been downloaded"));
        std::fs::create_dir(path.join("model")).unwrap();
        assert!(engine.prewarm().unwrap());
        drop(engine);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn a_missing_helper_reports_unavailable_with_a_reason() {
        let engine = SupertonicEngine::new(None, PathBuf::from("missing-model"));
        assert!(!engine.prewarm().unwrap());
        assert!(engine.last_failure().unwrap().contains("not installed"));
    }

    #[cfg(unix)]
    #[test]
    fn a_successful_start_clears_the_previous_reason() {
        let (engine, path) = fake_helper(false);
        engine.remember(Some(&StartFailure::PipesUnavailable));

        assert!(engine.prewarm().unwrap());

        assert_eq!(engine.last_failure(), None);
        drop(engine);
        std::fs::remove_dir_all(path).unwrap();
    }

    fn hello() -> SynthesisRequest {
        SynthesisRequest::new("Hi!", 0, 1.0).unwrap()
    }

    #[test]
    fn a_missing_model_reports_unavailable_and_never_starts_in_a_turn() {
        let engine = SupertonicEngine::new(None, PathBuf::from("missing-model"));

        assert!(!engine.prewarm().unwrap());
        assert_eq!(
            engine
                .render(&hello(), Duration::from_millis(750))
                .unwrap_err(),
            VoiceError::Unavailable
        );
    }

    #[cfg(unix)]
    #[test]
    fn persistent_helper_reuses_ready_model_and_reports_busy_without_waiting() {
        let (engine, path) = fake_helper(false);
        assert!(engine.prewarm().unwrap());
        assert!(engine.prewarm().unwrap());
        assert_eq!(
            engine
                .render(&hello(), Duration::from_millis(750))
                .unwrap()
                .len(),
            44
        );
        let lock = engine.running.lock().unwrap();
        assert_eq!(
            engine
                .render(&hello(), Duration::from_millis(750))
                .unwrap_err(),
            VoiceError::Busy
        );
        drop(lock);
        drop(engine);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn stalled_inference_is_killed_and_can_be_prewarmed_again() {
        let (engine, path) = fake_helper(true);
        assert!(engine.prewarm().unwrap());
        let started = std::time::Instant::now();
        assert_eq!(
            engine
                .render(&hello(), Duration::from_millis(750))
                .unwrap_err(),
            VoiceError::Timeout
        );
        assert!(started.elapsed() < Duration::from_secs(2));
        assert!(!engine.ready.load(Ordering::Acquire));
        assert!(engine.prewarm().unwrap());
        drop(engine);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    #[ignore = "Runs the real model from ENG_TRAINER_VOICE_MODEL; opt-in hardware latency regression check"]
    fn real_bundled_voice_latency() {
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("binaries/natural-voice");
        let model = std::env::var_os("ENG_TRAINER_VOICE_MODEL")
            .map(PathBuf::from)
            .unwrap();
        let engine = SupertonicEngine::new(Some(directory), model);
        let start = std::time::Instant::now();
        assert!(engine.prewarm().unwrap());
        let prewarm_ms = start.elapsed().as_millis();
        let lines = [
            "Hi!",
            "That sounds like a useful approach.",
            "What would you try first?",
            "Hi! What have you been up to today?",
            "I usually start by breaking the problem down.",
        ];
        let mut timings = Vec::new();
        for _ in 0..3 {
            for line in lines {
                let request = SynthesisRequest::new(line, 0, 1.0).unwrap();
                let start = std::time::Instant::now();
                engine.render(&request, Duration::from_secs(3)).unwrap();
                timings.push(start.elapsed().as_millis());
            }
        }
        timings.sort();
        println!(
            "real_local_voice: prewarm_ms={prewarm_ms} samples={} median_ms={} max_ms={}",
            timings.len(),
            timings[timings.len() / 2],
            timings[timings.len() - 1]
        );
        assert!(timings[timings.len() - 1] <= 3000);
    }
}
