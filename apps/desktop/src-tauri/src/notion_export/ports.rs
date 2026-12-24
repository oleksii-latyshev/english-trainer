use super::domain::{
    ExportData, FolderEntry, NotionConnection, NotionToken, ProfileSummary, SharedPage,
};
use super::error::NotionError;
use serde_json::Value;

pub trait TokenStore: Send + Sync {
    fn read(&self) -> Result<Option<NotionToken>, NotionError>;
    fn write(&self, token: &NotionToken) -> Result<(), NotionError>;
    fn remove(&self) -> Result<(), NotionError>;
}

pub trait NotionApi: Send + Sync {
    fn workspace_name(&self, token: &NotionToken) -> Result<String, NotionError>;
    fn shared_pages(&self, token: &NotionToken) -> Result<Vec<SharedPage>, NotionError>;
    fn folder_entries(
        &self,
        token: &NotionToken,
        folder_id: &str,
    ) -> Result<Vec<FolderEntry>, NotionError>;
    fn data_source_of(
        &self,
        token: &NotionToken,
        database_id: &str,
    ) -> Result<Option<String>, NotionError>;
    fn create_database(
        &self,
        token: &NotionToken,
        folder_id: &str,
        title: &str,
        properties: &Value,
    ) -> Result<String, NotionError>;
    fn create_child_page(
        &self,
        token: &NotionToken,
        folder_id: &str,
        title: &str,
    ) -> Result<String, NotionError>;
    fn replace_content(
        &self,
        token: &NotionToken,
        page_id: &str,
        markdown: &str,
    ) -> Result<(), NotionError>;
    fn find_row(
        &self,
        token: &NotionToken,
        data_source_id: &str,
        key: &str,
    ) -> Result<Option<String>, NotionError>;
    fn create_row(
        &self,
        token: &NotionToken,
        data_source_id: &str,
        properties: &Value,
    ) -> Result<String, NotionError>;
    fn update_row(
        &self,
        token: &NotionToken,
        page_id: &str,
        properties: &Value,
    ) -> Result<(), NotionError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentRow {
    pub page_id: String,
    pub fingerprint: String,
}

pub trait ExportStore: Send + Sync {
    fn installation_id(&self) -> Result<String, NotionError>;
    fn connection(&self) -> Result<Option<NotionConnection>, NotionError>;
    fn save_connection(&self, connection: &NotionConnection) -> Result<(), NotionError>;
    fn clear(&self) -> Result<(), NotionError>;
    fn snapshot(&self) -> Result<(ExportData, ProfileSummary), NotionError>;
    fn sent_row(&self, kind: &str, key: &str) -> Result<Option<SentRow>, NotionError>;
    fn save_row(&self, kind: &str, key: &str, row: &SentRow) -> Result<(), NotionError>;
    fn forget_row(&self, kind: &str, key: &str) -> Result<(), NotionError>;
    fn forget_kind(&self, kind: &str) -> Result<(), NotionError>;
}

pub trait Clock: Send + Sync {
    fn now_ms(&self) -> i64;
}
