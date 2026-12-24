use crate::learning::LearningStatus;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct NotionStatus {
    pub connected: bool,
    pub folder_title: Option<String>,
    pub workspace_name: Option<String>,
    pub last_synced_at_ms: Option<i64>,
    pub last_error: Option<String>,
    pub is_syncing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryStatus {
    New,
    Learning,
    Fixed,
    Archived,
}

impl EntryStatus {
    pub fn of_mistake(status: &str, ladder_step: i64, is_fixed: bool) -> Self {
        match LearningStatus::parse(status) {
            Some(LearningStatus::Archived) => Self::Archived,
            _ if is_fixed => Self::Fixed,
            Some(LearningStatus::New) if ladder_step <= 1 => Self::New,
            _ => Self::Learning,
        }
    }

    pub fn of_phrase(status: &str) -> Self {
        match LearningStatus::parse(status) {
            Some(LearningStatus::Archived) => Self::Archived,
            Some(LearningStatus::Stable) => Self::Fixed,
            Some(LearningStatus::New) => Self::New,
            _ => Self::Learning,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::New => "New",
            Self::Learning => "Learning",
            Self::Fixed => "Fixed",
            Self::Archived => "Archived",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mistake_status_follows_archive_then_the_ladder() {
        assert_eq!(
            EntryStatus::of_mistake("archived", 4, true),
            EntryStatus::Archived
        );
        assert_eq!(
            EntryStatus::of_mistake("learning", 4, true),
            EntryStatus::Fixed
        );
        assert_eq!(EntryStatus::of_mistake("new", 1, false), EntryStatus::New);
        assert_eq!(
            EntryStatus::of_mistake("new", 2, false),
            EntryStatus::Learning
        );
    }

    #[test]
    fn a_stable_phrase_counts_as_fixed() {
        assert_eq!(EntryStatus::of_phrase("stable"), EntryStatus::Fixed);
        assert_eq!(EntryStatus::of_phrase("improving"), EntryStatus::Learning);
    }
}
