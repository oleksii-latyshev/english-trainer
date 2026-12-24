use super::*;
use crate::notion_export::domain::{RuleCount, SharedPage};
use crate::notion_export::test_support::{a_mistake, a_talk};
use std::collections::BTreeMap;

#[derive(Default)]
struct FakeNotion {
    calls: Mutex<Vec<String>>,
    pages: Mutex<Vec<SharedPage>>,
    entries: Mutex<Vec<FolderEntry>>,
    refuses_talk_links: Mutex<bool>,
    rows_by_key: Mutex<HashMap<String, String>>,
    gone_pages: Mutex<Vec<String>>,
    created: Mutex<u32>,
    failure: Mutex<Option<fn() -> NotionError>>,
    disconnect_on_create_row: Mutex<Option<NotionService>>,
}

impl FakeNotion {
    fn log(&self, call: impl Into<String>) {
        lock(&self.calls).push(call.into());
    }

    fn next_id(&self, kind: &str) -> String {
        let mut created = lock(&self.created);
        *created += 1;
        format!("{kind}-{created}")
    }

    fn take_calls(&self) -> Vec<String> {
        std::mem::take(&mut lock(&self.calls))
    }
}

impl NotionApi for FakeNotion {
    fn workspace_name(&self, _: &NotionToken) -> Result<String, NotionError> {
        Ok("Mine".into())
    }

    fn shared_pages(&self, _: &NotionToken) -> Result<Vec<SharedPage>, NotionError> {
        Ok(lock(&self.pages).clone())
    }

    fn folder_entries(&self, _: &NotionToken, _: &str) -> Result<Vec<FolderEntry>, NotionError> {
        Ok(lock(&self.entries).clone())
    }

    fn data_source_of(
        &self,
        _: &NotionToken,
        database_id: &str,
    ) -> Result<Option<String>, NotionError> {
        Ok(Some(format!("source of {database_id}")))
    }

    fn create_database(
        &self,
        _: &NotionToken,
        _: &str,
        title: &str,
        _: &Value,
    ) -> Result<String, NotionError> {
        self.log(format!("create database {title}"));
        lock(&self.entries).push(FolderEntry {
            id: title.to_owned(),
            title: title.to_owned(),
            kind: FolderEntryKind::Database,
        });
        Ok(self.next_id("source"))
    }

    fn create_child_page(
        &self,
        _: &NotionToken,
        _: &str,
        title: &str,
    ) -> Result<String, NotionError> {
        self.log(format!("create page {title}"));
        let id = self.next_id("profile");
        lock(&self.entries).push(FolderEntry {
            id: id.clone(),
            title: title.to_owned(),
            kind: FolderEntryKind::Page,
        });
        Ok(id)
    }

    fn replace_content(&self, _: &NotionToken, _: &str, _: &str) -> Result<(), NotionError> {
        self.log("replace content");
        Ok(())
    }

    fn find_row(&self, _: &NotionToken, _: &str, key: &str) -> Result<Option<String>, NotionError> {
        Ok(lock(&self.rows_by_key).get(key).cloned())
    }

    fn create_row(
        &self,
        _: &NotionToken,
        _: &str,
        properties: &Value,
    ) -> Result<String, NotionError> {
        if *lock(&self.refuses_talk_links) && links_to_talk(properties) {
            return Err(NotionError::Gone);
        }
        if let Some(failure) = *lock(&self.failure) {
            return Err(failure());
        }
        if let Some(service) = lock(&self.disconnect_on_create_row).take() {
            service.disconnect()?;
        }
        self.log("create row");
        Ok(self.next_id("row"))
    }

    fn update_row(&self, _: &NotionToken, page_id: &str, _: &Value) -> Result<(), NotionError> {
        if lock(&self.gone_pages).iter().any(|gone| gone == page_id) {
            return Err(NotionError::Gone);
        }
        self.log(format!("update {page_id}"));
        Ok(())
    }
}

#[derive(Default)]
struct MemoryTokens(Mutex<Option<NotionToken>>);

impl TokenStore for MemoryTokens {
    fn read(&self) -> Result<Option<NotionToken>, NotionError> {
        Ok(lock(&self.0).clone())
    }

    fn write(&self, token: &NotionToken) -> Result<(), NotionError> {
        *lock(&self.0) = Some(token.clone());
        Ok(())
    }

    fn remove(&self) -> Result<(), NotionError> {
        *lock(&self.0) = None;
        Ok(())
    }
}

#[derive(Default)]
struct MemoryStore {
    connection: Mutex<Option<NotionConnection>>,
    rows: Mutex<BTreeMap<(String, String), SentRow>>,
    data: Mutex<ExportData>,
}

impl ExportStore for MemoryStore {
    fn installation_id(&self) -> Result<String, NotionError> {
        Ok("computer".into())
    }

    fn connection(&self) -> Result<Option<NotionConnection>, NotionError> {
        Ok(lock(&self.connection).clone())
    }

    fn save_connection(&self, connection: &NotionConnection) -> Result<(), NotionError> {
        *lock(&self.connection) = Some(connection.clone());
        Ok(())
    }

    fn clear(&self) -> Result<(), NotionError> {
        *lock(&self.connection) = None;
        lock(&self.rows).clear();
        Ok(())
    }

    fn snapshot(&self) -> Result<(ExportData, ProfileSummary), NotionError> {
        let profile = ProfileSummary {
            open_rules: vec![RuleCount {
                title: "Articles",
                open: 1,
            }],
            ..ProfileSummary::default()
        };
        Ok((lock(&self.data).clone(), profile))
    }

    fn sent_row(&self, kind: &str, key: &str) -> Result<Option<SentRow>, NotionError> {
        Ok(lock(&self.rows).get(&(kind.into(), key.into())).cloned())
    }

    fn save_row(&self, kind: &str, key: &str, row: &SentRow) -> Result<(), NotionError> {
        lock(&self.rows).insert((kind.into(), key.into()), row.clone());
        Ok(())
    }

    fn forget_row(&self, kind: &str, key: &str) -> Result<(), NotionError> {
        lock(&self.rows).remove(&(kind.into(), key.into()));
        Ok(())
    }

    fn forget_kind(&self, kind: &str) -> Result<(), NotionError> {
        lock(&self.rows).retain(|(stored, _), _| stored != kind);
        Ok(())
    }
}

struct FixedClock;

impl Clock for FixedClock {
    fn now_ms(&self) -> i64 {
        1_000
    }
}

struct Setup {
    service: NotionService,
    api: Arc<FakeNotion>,
    tokens: Arc<MemoryTokens>,
    store: Arc<MemoryStore>,
}

fn connected() -> Setup {
    let api = Arc::new(FakeNotion::default());
    lock(&api.pages).push(SharedPage {
        id: "folder".into(),
        title: "English".into(),
        parent_page_id: None,
        is_inside_database: false,
    });
    let tokens = Arc::new(MemoryTokens::default());
    let store = Arc::new(MemoryStore::default());
    *lock(&store.data) = ExportData {
        talks: vec![a_talk(1)],
        mistakes: vec![a_mistake("he go")],
        phrases: Vec::new(),
    };
    let service = NotionService::new(
        api.clone(),
        tokens.clone(),
        store.clone(),
        Arc::new(FixedClock),
    );
    service.connect("token").unwrap();
    Setup {
        service,
        api,
        tokens,
        store,
    }
}

#[test]
fn the_first_sync_creates_the_places_and_the_next_sends_nothing() {
    let setup = connected();
    setup.service.sync_once();
    let calls = setup.api.take_calls();
    assert_eq!(
        calls,
        [
            "create database Talks",
            "create database Mistakes",
            "create database Phrases",
            "create page My English",
            "create row",
            "create row",
            "replace content",
        ]
    );
    let status = setup.service.status().unwrap();
    assert_eq!(status.last_synced_at_ms, Some(1_000));
    assert_eq!(status.last_error, None);
    assert!(!status.is_syncing);
    setup.service.sync_once();
    assert!(setup.api.take_calls().is_empty());
}

#[test]
fn only_a_changed_row_is_sent() {
    let setup = connected();
    setup.service.sync_once();
    setup.api.take_calls();
    lock(&setup.store.data).mistakes[0].times_seen = 2;
    setup.service.sync_once();
    let calls = setup.api.take_calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(calls[0].starts_with("update row-"));
}

#[test]
fn an_existing_table_and_row_are_reused() {
    let setup = connected();
    lock(&setup.api.entries).push(FolderEntry {
        id: "kept".into(),
        title: "Mistakes".into(),
        kind: FolderEntryKind::Database,
    });
    lock(&setup.api.rows_by_key).insert(mistake_key("he go"), "found".into());
    setup.service.sync_once();
    let calls = setup.api.take_calls();
    assert!(!calls.contains(&"create database Mistakes".to_owned()));
    assert!(calls.contains(&"update found".to_owned()));
}

#[test]
fn a_row_deleted_in_notion_is_created_again() {
    let setup = connected();
    setup.service.sync_once();
    let page_id = setup
        .store
        .sent_row("mistake", &mistake_key("he go"))
        .unwrap()
        .unwrap()
        .page_id;
    lock(&setup.api.gone_pages).push(page_id);
    lock(&setup.store.data).mistakes[0].times_seen = 2;
    setup.api.take_calls();
    setup.service.sync_once();
    assert_eq!(setup.api.take_calls(), ["create row"]);
}

#[test]
fn a_failure_is_stored_for_the_learner_and_cleared_by_the_next_success() {
    let setup = connected();
    *lock(&setup.api.failure) = Some(|| NotionError::Unreachable);
    setup.service.sync_once();
    let status = setup.service.status().unwrap();
    assert_eq!(
        status.last_error,
        Some(NotionError::Unreachable.to_string())
    );
    assert_eq!(status.last_synced_at_ms, None);
    *lock(&setup.api.failure) = None;
    setup.service.sync_once();
    assert_eq!(setup.service.status().unwrap().last_error, None);
}

#[test]
fn disconnect_wins_over_a_running_sync() {
    let setup = connected();
    *lock(&setup.api.disconnect_on_create_row) = Some(setup.service.clone());
    setup.service.sync_once();
    assert_eq!(setup.store.connection().unwrap(), None);
    assert_eq!(setup.tokens.read().unwrap(), None);
    assert!(lock(&setup.store.rows).is_empty());
    assert!(!setup.service.status().unwrap().connected);
}

#[test]
fn a_sync_without_a_connection_is_refused() {
    let setup = connected();
    setup.service.disconnect().unwrap();
    assert!(matches!(
        setup.service.request_sync(),
        Err(NotionError::NotConnected)
    ));
}

#[test]
fn reconnecting_right_after_the_first_sync_reuses_the_places() {
    let setup = connected();
    setup.service.sync_once();
    setup.service.disconnect().unwrap();
    setup.service.connect("token").unwrap();
    setup.api.take_calls();
    setup.service.sync_once();
    let calls = setup.api.take_calls();
    assert!(
        !calls
            .iter()
            .any(|call| call.starts_with("create database") || call.starts_with("create page")),
        "{calls:?}"
    );
}

#[test]
fn a_mistake_is_sent_without_its_talk_when_notion_refuses_the_link() {
    let setup = connected();
    lock(&setup.store.data).mistakes[0].session_id = Some(1);
    *lock(&setup.api.refuses_talk_links) = true;
    setup.service.sync_once();
    assert_eq!(setup.service.status().unwrap().last_error, None);
    setup.api.take_calls();
    setup.service.sync_once();
    assert!(setup.api.take_calls().is_empty());
}

#[test]
fn a_requested_sync_shows_as_running_until_it_ends() {
    let setup = connected();
    let (sender, _receiver) = mpsc::channel();
    *lock(&setup.service.inner.wake) = Some(sender);
    setup.service.request_sync().unwrap();
    assert!(setup.service.status().unwrap().is_syncing);
    setup.service.sync_once();
    assert!(!setup.service.status().unwrap().is_syncing);
}
