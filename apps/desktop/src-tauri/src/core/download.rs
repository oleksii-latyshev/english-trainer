use std::{
    io::Read,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};

pub const CHUNK_BYTES: usize = 256 * 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const STALL_TIMEOUT: Duration = Duration::from_secs(60);
const CANCEL_POLL: Duration = Duration::from_millis(250);
const TOTAL_TIMEOUT: Duration = Duration::from_secs(2 * 60 * 60);
const QUEUED_CHUNKS: usize = 4;

pub fn http_client() -> Option<&'static reqwest::blocking::Client> {
    static CLIENT: OnceLock<Option<reqwest::blocking::Client>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::blocking::Client::builder()
                .connect_timeout(CONNECT_TIMEOUT)
                .timeout(TOTAL_TIMEOUT)
                .build()
                .ok()
        })
        .as_ref()
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub struct ChunkReader<'a> {
    chunks: mpsc::Receiver<std::io::Result<Vec<u8>>>,
    pending: Vec<u8>,
    offset: usize,
    cancel: &'a AtomicBool,
}

impl<'a> ChunkReader<'a> {
    pub fn spawn(mut source: impl Read + Send + 'static, cancel: &'a AtomicBool) -> Self {
        let (sender, chunks) = mpsc::sync_channel(QUEUED_CHUNKS);
        thread::spawn(move || loop {
            let mut chunk = vec![0u8; CHUNK_BYTES];
            let message = match source.read(&mut chunk) {
                Ok(0) => return,
                Ok(count) => {
                    chunk.truncate(count);
                    Ok(chunk)
                }
                Err(error) => Err(error),
            };
            let is_error = message.is_err();
            if sender.send(message).is_err() || is_error {
                return;
            }
        });
        Self {
            chunks,
            pending: Vec::new(),
            offset: 0,
            cancel,
        }
    }
}

impl Read for ChunkReader<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.offset >= self.pending.len() {
            let waiting_since = Instant::now();
            loop {
                if self.cancel.load(Ordering::Acquire) {
                    return Err(std::io::ErrorKind::Interrupted.into());
                }
                match self.chunks.recv_timeout(CANCEL_POLL) {
                    Ok(chunk) => {
                        self.pending = chunk?;
                        self.offset = 0;
                        break;
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(0),
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        if waiting_since.elapsed() > STALL_TIMEOUT {
                            return Err(std::io::ErrorKind::TimedOut.into());
                        }
                    }
                }
            }
        }
        let count = buffer.len().min(self.pending.len() - self.offset);
        buffer[..count].copy_from_slice(&self.pending[self.offset..self.offset + count]);
        self.offset += count;
        Ok(count)
    }
}
