use crate::learning::models::MemoryTranslated;
use tauri::{AppHandle, Emitter};

pub fn memory_translated_notifier(handle: AppHandle) -> impl Fn(usize) + Send + Sync + 'static {
    move |translated| {
        let event = MemoryTranslated {
            translated: u32::try_from(translated).unwrap_or(u32::MAX),
        };
        drop(handle.emit("memory-translated", event));
    }
}
