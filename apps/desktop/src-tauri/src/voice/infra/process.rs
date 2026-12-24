use crate::platform::executable_file_name;
use crate::voice::{
    domain::SynthesisRequest,
    error::{StartFailure, VoiceError},
};
use std::{
    io::{Read, Write},
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    sync::{
        mpsc::{self, Receiver},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

const MAX_WAVE_BYTES: usize = 44 + 44100 * 60 * 2;
const READY_TAG: [u8; 4] = *b"TTS1";
const STDERR_TAIL_BYTES: usize = 400;
const STDERR_DRAIN_TIMEOUT: Duration = Duration::from_millis(300);

#[cfg(windows)]
fn hidden(mut command: Command) -> Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

#[cfg(not(windows))]
fn hidden(command: Command) -> Command {
    command
}

pub struct Running {
    child: Child,
    stdin: ChildStdin,
    frames: Receiver<Vec<u8>>,
    reader: Option<JoinHandle<()>>,
    stderr_done: Receiver<()>,
}

type StderrTail = Arc<Mutex<Vec<u8>>>;

fn collect_stderr_tail(mut stderr: impl Read, tail: &StderrTail) {
    let mut chunk = [0; 256];
    while let Ok(read) = stderr.read(&mut chunk) {
        if read == 0 {
            return;
        }
        let mut tail = tail.lock().unwrap_or_else(|p| p.into_inner());
        tail.extend_from_slice(&chunk[..read]);
        let excess = tail.len().saturating_sub(STDERR_TAIL_BYTES);
        tail.drain(..excess);
    }
}

fn printable_tail(tail: &StderrTail) -> String {
    let bytes = tail.lock().unwrap_or_else(|p| p.into_inner()).clone();
    String::from_utf8_lossy(&bytes)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn ignore_already_exited<T, E>(_outcome: Result<T, E>) {}

impl Drop for Running {
    fn drop(&mut self) {
        ignore_already_exited(self.child.kill());
        ignore_already_exited(self.child.wait());
        if let Some(reader) = self.reader.take() {
            ignore_already_exited(reader.join());
        }
    }
}

impl Running {
    pub fn spawn(
        directory: &Path,
        model: &Path,
        startup_timeout: Duration,
    ) -> Result<Self, StartFailure> {
        let executable = directory.join(executable_file_name("speech"));
        let mut child = hidden(Command::new(executable))
            .arg(model)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| StartFailure::SpawnFailed {
                os_code: error.raw_os_error(),
            })?;
        let (Some(stdin), Some(mut stdout), Some(stderr)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            ignore_already_exited(child.kill());
            ignore_already_exited(child.wait());
            return Err(StartFailure::PipesUnavailable);
        };
        let tail = StderrTail::default();
        let stderr_tail = Arc::clone(&tail);
        let (stderr_finished, stderr_done) = mpsc::channel();
        thread::spawn(move || {
            collect_stderr_tail(stderr, &stderr_tail);
            ignore_already_exited(stderr_finished.send(()));
        });
        let (sender, frames) = mpsc::channel();
        let reader = thread::spawn(move || {
            let mut ready = [0; 4];
            if stdout.read_exact(&mut ready).is_err() || ready != READY_TAG {
                return;
            }
            if sender.send(Vec::new()).is_err() {
                return;
            }
            while let Ok(frame) = read_frame(&mut stdout) {
                if sender.send(frame).is_err() {
                    return;
                }
            }
        });
        let mut running = Self {
            child,
            stdin,
            frames,
            reader: Some(reader),
            stderr_done,
        };
        match running.frames.recv_timeout(startup_timeout) {
            Ok(_) => Ok(running),
            Err(mpsc::RecvTimeoutError::Timeout) => Err(StartFailure::StartupTimeout {
                stderr: running.stderr_after_exit(&tail, false),
            }),
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let code = running.exit_code();
                Err(StartFailure::ExitedEarly {
                    code,
                    stderr: running.stderr_after_exit(&tail, true),
                })
            }
        }
    }

    fn exit_code(&mut self) -> Option<i32> {
        ignore_already_exited(self.child.kill());
        self.child.wait().ok().and_then(|status| status.code())
    }

    fn stderr_after_exit(&mut self, tail: &StderrTail, has_exited: bool) -> String {
        if !has_exited {
            ignore_already_exited(self.child.kill());
            ignore_already_exited(self.child.wait());
        }
        ignore_already_exited(self.stderr_done.recv_timeout(STDERR_DRAIN_TIMEOUT));
        printable_tail(tail)
    }

    pub fn request(
        &mut self,
        request: &SynthesisRequest,
        deadline: Duration,
    ) -> Result<Vec<u8>, VoiceError> {
        let text = request.text();
        let length = u32::try_from(text.len()).map_err(|_| VoiceError::InvalidRequest)?;
        let mut bytes = Vec::with_capacity(12 + text.len());
        bytes.extend(length.to_le_bytes());
        bytes.extend(request.voice_id().to_le_bytes());
        bytes.extend(request.speed().to_le_bytes());
        bytes.extend(text.as_bytes());
        self.stdin
            .write_all(&bytes)
            .and_then(|()| self.stdin.flush())
            .map_err(|_| VoiceError::ProcessFailed)?;
        let wav = self
            .frames
            .recv_timeout(deadline)
            .map_err(|error| match error {
                mpsc::RecvTimeoutError::Timeout => VoiceError::Timeout,
                mpsc::RecvTimeoutError::Disconnected => VoiceError::ProcessFailed,
            })?;
        if wav.len() < 44 || &wav[..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
            return Err(VoiceError::ProcessFailed);
        }
        Ok(wav)
    }
}

pub fn read_frame(reader: &mut impl Read) -> std::io::Result<Vec<u8>> {
    let mut size = [0; 4];
    reader.read_exact(&mut size)?;
    let size = u32::from_le_bytes(size) as usize;
    if !(44..=MAX_WAVE_BYTES).contains(&size) {
        return Err(std::io::Error::other("Invalid local speech frame length"));
    }
    let mut frame = vec![0; size];
    reader.read_exact(&mut frame)?;
    Ok(frame)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stderr_keeps_only_a_bounded_tail_on_one_line() {
        let tail = StderrTail::default();
        let noisy = format!("{}\nlast  words\n", "x".repeat(2 * STDERR_TAIL_BYTES));
        collect_stderr_tail(std::io::Cursor::new(noisy.into_bytes()), &tail);

        let printed = printable_tail(&tail);

        assert!(printed.len() <= STDERR_TAIL_BYTES);
        assert!(printed.ends_with("last words"));
    }

    #[test]
    fn malformed_or_truncated_frames_are_bounded() {
        for size in [0u32, 43, u32::MAX] {
            assert!(read_frame(&mut std::io::Cursor::new(size.to_le_bytes())).is_err());
        }
        let mut data = 44u32.to_le_bytes().to_vec();
        data.extend([0; 10]);
        assert!(read_frame(&mut std::io::Cursor::new(data)).is_err());
    }
}
