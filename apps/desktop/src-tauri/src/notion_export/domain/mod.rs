mod folder;
mod profile_page;
mod properties;
mod schema;
mod status;
mod token;

pub use folder::{choose_folder, find_child_page, find_table, SharedDataSource, SharedPage};
pub use profile_page::{profile_markdown, ProfileSummary, RuleCount};
pub use properties::{
    fingerprint, mistake_key, mistake_properties, phrase_key, phrase_properties, talk_key,
    talk_properties, ExportData, MistakeExport, PhraseExport, TalkExport,
};
pub use schema::{Table, PROFILE_PAGE_TITLE};
pub use status::{EntryStatus, NotionStatus};
pub use token::NotionToken;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotionConnection {
    pub folder_page_id: String,
    pub folder_title: String,
    pub workspace_name: String,
    pub mistakes_source_id: Option<String>,
    pub phrases_source_id: Option<String>,
    pub talks_source_id: Option<String>,
    pub profile_page_id: Option<String>,
    pub last_synced_at_ms: Option<i64>,
    pub last_error: Option<String>,
}

impl NotionConnection {
    pub fn new(folder_page_id: String, folder_title: String, workspace_name: String) -> Self {
        Self {
            folder_page_id,
            folder_title,
            workspace_name,
            mistakes_source_id: None,
            phrases_source_id: None,
            talks_source_id: None,
            profile_page_id: None,
            last_synced_at_ms: None,
            last_error: None,
        }
    }

    pub fn source_id(&self, table: Table) -> Option<&String> {
        match table {
            Table::Talks => self.talks_source_id.as_ref(),
            Table::Mistakes => self.mistakes_source_id.as_ref(),
            Table::Phrases => self.phrases_source_id.as_ref(),
        }
    }

    pub fn set_source_id(&mut self, table: Table, id: Option<String>) {
        match table {
            Table::Talks => self.talks_source_id = id,
            Table::Mistakes => self.mistakes_source_id = id,
            Table::Phrases => self.phrases_source_id = id,
        }
    }
}
