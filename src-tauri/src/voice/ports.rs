use super::{
    domain::{SynthesisRequest, VoiceModelProgress},
    error::VoiceError,
};
use std::{sync::atomic::AtomicBool, time::Duration};

pub trait SpeechEngine: Send + Sync {
    fn prewarm(&self) -> Result<bool, VoiceError>;
    fn render(&self, request: &SynthesisRequest, deadline: Duration)
        -> Result<Vec<u8>, VoiceError>;

    fn last_failure(&self) -> Option<String> {
        None
    }
}

pub trait VoiceModelStore: Send + Sync {
    fn is_installed(&self) -> bool;
    fn download(
        &self,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(VoiceModelProgress),
    ) -> Result<(), VoiceError>;
}
