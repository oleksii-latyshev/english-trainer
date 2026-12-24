use serde::Serialize;
use ts_rs::TS;

pub struct VoiceModelSource {
    pub directory: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
    pub size_bytes: u64,
}

pub const SUPERTONIC_MODEL: VoiceModelSource = VoiceModelSource {
    directory: "sherpa-onnx-supertonic-3-tts-int8-2026-05-11",
    url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/sherpa-onnx-supertonic-3-tts-int8-2026-05-11.tar.bz2",
    sha256: "82fa96f91c4ef8abaae3a14a3f4153facf88bed821d1f7331cec2700f432c427",
    size_bytes: 128_774_318,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct VoiceModelProgress {
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct VoiceModelOffer {
    pub size_bytes: u64,
    pub is_installed: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pinned_model_is_a_checksummed_release_archive() {
        assert!(SUPERTONIC_MODEL.url.starts_with("https://"));
        assert!(SUPERTONIC_MODEL
            .url
            .ends_with(&format!("{}.tar.bz2", SUPERTONIC_MODEL.directory)));
        assert_eq!(SUPERTONIC_MODEL.sha256.len(), 64);
    }

    #[test]
    fn the_test_fetch_script_pins_the_same_archive_as_the_app() {
        let script = include_str!("../../../../scripts/fetch-voice-model.sh");
        assert!(script.contains(SUPERTONIC_MODEL.sha256));
        assert!(script.contains(SUPERTONIC_MODEL.directory));
    }
}
