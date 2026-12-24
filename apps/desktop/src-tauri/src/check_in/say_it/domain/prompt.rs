use super::targets::{Source, TargetKey, TargetKind};
use serde::Serialize;
use ts_rs::TS;

pub const PROMPT_LIFETIME_MS: i64 = 24 * 60 * 60 * 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPrompt {
    pub key: TargetKey,
    pub kind: TargetKind,
    pub source: Source,
    pub target: String,
    pub cue: String,
    pub native_language: String,
    pub english: String,
    pub used_wording: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedPrompt {
    pub id: u64,
    pub key: TargetKey,
    pub kind: TargetKind,
    pub source: Source,
    pub target: String,
    pub cue: String,
    pub native_language: String,
    pub english: String,
    pub used_wording: String,
    pub created_at: i64,
}

impl CachedPrompt {
    pub fn is_valid(&self, now_ms: i64, native_language: &str) -> bool {
        self.native_language == native_language && now_ms - self.created_at < PROMPT_LIFETIME_MS
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SayItPrompt {
    pub id: u64,
    pub cue: String,
    pub target: String,
    pub target_kind: TargetKind,
}

impl From<&CachedPrompt> for SayItPrompt {
    fn from(prompt: &CachedPrompt) -> Self {
        Self {
            id: prompt.id,
            cue: prompt.cue.clone(),
            target: prompt.target.clone(),
            target_kind: prompt.kind,
        }
    }
}

pub fn speaks_a_foreign_language(native_language: &str) -> bool {
    let code = native_language.trim().to_lowercase();
    !code.is_empty() && code != "en" && !code.starts_with("en-")
}
