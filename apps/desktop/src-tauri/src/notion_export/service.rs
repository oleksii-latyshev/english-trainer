use super::domain::{
    choose_folder, find_child_page, find_table, fingerprint, mistake_key, mistake_properties,
    phrase_key, phrase_properties, profile_markdown, talk_key, talk_properties, ExportData,
    NotionConnection, NotionStatus, NotionToken, ProfileSummary, Table, PROFILE_PAGE_TITLE,
};
use super::error::NotionError;
use super::ports::{Clock, ExportStore, NotionApi, SentRow, TokenStore};
use crate::diagnostics;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::Duration;

const FIRST_SYNC_DELAY: Duration = Duration::from_secs(30);
const SYNC_INTERVAL: Duration = Duration::from_secs(15 * 60);
const PROFILE_KIND: &str = "profile";
const PROFILE_KEY: &str = "my-english";

#[derive(Clone)]
pub struct NotionService {
    inner: Arc<Inner>,
}

struct Inner {
    api: Arc<dyn NotionApi>,
    tokens: Arc<dyn TokenStore>,
    store: Arc<dyn ExportStore>,
    clock: Arc<dyn Clock>,
    generation: Mutex<u64>,
    running: Mutex<()>,
    is_syncing: AtomicBool,
    wake: Mutex<Option<mpsc::Sender<()>>>,
}

struct Run {
    token: NotionToken,
    connection: NotionConnection,
    generation: u64,
    refused: bool,
}

impl NotionService {
    pub fn new(
        api: Arc<dyn NotionApi>,
        tokens: Arc<dyn TokenStore>,
        store: Arc<dyn ExportStore>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                api,
                tokens,
                store,
                clock,
                generation: Mutex::new(0),
                running: Mutex::new(()),
                is_syncing: AtomicBool::new(false),
                wake: Mutex::new(None),
            }),
        }
    }

    pub fn start(&self) -> std::io::Result<()> {
        let (sender, receiver) = mpsc::channel();
        *lock(&self.inner.wake) = Some(sender);
        let service = self.clone();
        std::thread::Builder::new()
            .name("notion-sync".to_owned())
            .spawn(move || {
                let mut wait = FIRST_SYNC_DELAY;
                loop {
                    if let Err(RecvTimeoutError::Disconnected) = receiver.recv_timeout(wait) {
                        return;
                    }
                    wait = SYNC_INTERVAL;
                    service.sync_once();
                }
            })
            .map(|_| ())
    }

    pub fn status(&self) -> Result<NotionStatus, NotionError> {
        let connection = self.inner.store.connection()?;
        let is_connected = connection.is_some();
        let (folder_title, workspace_name, last_synced_at_ms, last_error) =
            connection.map_or((None, None, None, None), |connection| {
                (
                    Some(connection.folder_title),
                    Some(connection.workspace_name),
                    connection.last_synced_at_ms,
                    connection.last_error,
                )
            });
        Ok(NotionStatus {
            connected: is_connected,
            folder_title,
            workspace_name,
            last_synced_at_ms,
            last_error,
            is_syncing: is_connected && self.inner.is_syncing.load(Ordering::SeqCst),
        })
    }

    pub fn connect(&self, token: &str) -> Result<(), NotionError> {
        let token = NotionToken::parse(token)?;
        let started_at = *lock(&self.inner.generation);
        let workspace = self.inner.api.workspace_name(&token)?;
        let pages = self.inner.api.shared_pages(&token)?;
        let folder = choose_folder(&pages)?;
        let connection = NotionConnection::new(folder.id.clone(), folder.title.clone(), workspace);
        {
            let mut generation = lock(&self.inner.generation);
            if *generation != started_at {
                return Err(NotionError::Cancelled);
            }
            *generation += 1;
            self.inner.store.clear()?;
            self.inner.tokens.write(&token)?;
            self.inner.store.save_connection(&connection)?;
        }
        self.request_sync()
    }

    pub fn disconnect(&self) -> Result<(), NotionError> {
        let mut generation = lock(&self.inner.generation);
        *generation += 1;
        self.inner.tokens.remove()?;
        self.inner.store.clear()
    }

    pub fn request_sync(&self) -> Result<(), NotionError> {
        if self.inner.store.connection()?.is_none() {
            return Err(NotionError::NotConnected);
        }
        if let Some(wake) = lock(&self.inner.wake).as_ref() {
            if wake.send(()).is_ok() {
                self.inner.is_syncing.store(true, Ordering::SeqCst);
            }
        }
        Ok(())
    }

    pub fn sync_once(&self) {
        let _running = match self.inner.running.try_lock() {
            Ok(guard) => guard,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return,
        };
        self.inner.is_syncing.store(true, Ordering::SeqCst);
        let generation = *lock(&self.inner.generation);
        let outcome = self.sync_connected(generation);
        self.inner.is_syncing.store(false, Ordering::SeqCst);
        if let Err(error) = outcome {
            if !matches!(error, NotionError::Cancelled) {
                diagnostics::log("notion", format_args!("Sync failed: {error}"));
                if let Err(unsaved) = self.record_failure(generation, &error) {
                    diagnostics::log("notion", format_args!("{unsaved}"));
                }
            }
        }
    }

    fn record_failure(&self, generation: u64, error: &NotionError) -> Result<(), NotionError> {
        self.write(generation, |store| match store.connection()? {
            Some(mut connection) => {
                connection.last_error = Some(error.to_string());
                store.save_connection(&connection)
            }
            None => Ok(()),
        })
    }

    fn write<T>(
        &self,
        generation: u64,
        work: impl FnOnce(&dyn ExportStore) -> Result<T, NotionError>,
    ) -> Result<T, NotionError> {
        let current = lock(&self.inner.generation);
        if *current != generation {
            return Err(NotionError::Cancelled);
        }
        work(self.inner.store.as_ref())
    }

    fn check_current(&self, run: &Run) -> Result<(), NotionError> {
        if *lock(&self.inner.generation) == run.generation {
            Ok(())
        } else {
            Err(NotionError::Cancelled)
        }
    }

    fn save_run_connection(&self, run: &Run) -> Result<(), NotionError> {
        self.write(run.generation, |store| {
            store.save_connection(&run.connection)
        })
    }

    fn sync_connected(&self, generation: u64) -> Result<(), NotionError> {
        let Some(connection) = self.inner.store.connection()? else {
            return Ok(());
        };
        let token = self.inner.tokens.read()?.ok_or(NotionError::TokenStorage)?;
        let mut run = Run {
            token,
            connection,
            generation,
            refused: false,
        };
        self.ensure_places(&mut run)?;
        let (data, profile) = self.inner.store.snapshot()?;
        self.send_rows(&mut run, &data)?;
        self.send_profile(&mut run, &profile)?;
        if run.refused {
            return Err(NotionError::Rejected);
        }
        run.connection.last_synced_at_ms = Some(self.inner.clock.now_ms());
        run.connection.last_error = None;
        self.save_run_connection(&run)
    }

    fn ensure_places(&self, run: &mut Run) -> Result<(), NotionError> {
        let missing: Vec<Table> = Table::IN_SYNC_ORDER
            .into_iter()
            .filter(|table| run.connection.source_id(*table).is_none())
            .collect();
        if !missing.is_empty() {
            let sources = self.inner.api.shared_data_sources(&run.token)?;
            for table in missing {
                self.check_current(run)?;
                let id = match self.existing_table(run, &sources, table)? {
                    Some(id) => id,
                    None => self.inner.api.create_database(
                        &run.token,
                        &run.connection.folder_page_id,
                        table.title(),
                        &table.properties(run.connection.talks_source_id.as_deref()),
                    )?,
                };
                run.connection.set_source_id(table, Some(id));
                self.save_run_connection(run)?;
            }
        }
        if run.connection.profile_page_id.is_none() {
            let pages = self.inner.api.shared_pages(&run.token)?;
            let folder = &run.connection.folder_page_id;
            self.check_current(run)?;
            let id = match find_child_page(&pages, folder, PROFILE_PAGE_TITLE) {
                Some(page) => page.id.clone(),
                None => self
                    .inner
                    .api
                    .create_child_page(&run.token, folder, PROFILE_PAGE_TITLE)?,
            };
            run.connection.profile_page_id = Some(id);
            self.save_run_connection(run)?;
        }
        Ok(())
    }

    fn existing_table(
        &self,
        run: &Run,
        sources: &[super::domain::SharedDataSource],
        table: Table,
    ) -> Result<Option<String>, NotionError> {
        for source in find_table(sources, table) {
            let parent = match (&source.parent_page_id, &source.database_id) {
                (Some(parent), _) => Some(parent.clone()),
                (None, Some(database_id)) => self
                    .inner
                    .api
                    .database_parent_page(&run.token, database_id)?,
                (None, None) => None,
            };
            if parent.as_ref() == Some(&run.connection.folder_page_id) {
                return Ok(Some(source.id.clone()));
            }
        }
        Ok(None)
    }

    fn send_rows(&self, run: &mut Run, data: &ExportData) -> Result<(), NotionError> {
        let installation = self.inner.store.installation_id()?;
        let mut talk_pages = HashMap::new();
        for talk in &data.talks {
            let key = talk_key(&installation, talk.session_id);
            let properties = talk_properties(talk, &key);
            if let Some(page_id) = self.send_row(run, Table::Talks, &key, &properties)? {
                talk_pages.insert(talk.session_id, page_id);
            }
        }
        let talk_page = |session_id: Option<u64>| {
            session_id
                .and_then(|id| talk_pages.get(&id))
                .map(String::as_str)
        };
        for mistake in &data.mistakes {
            let key = mistake_key(&mistake.normalized_key);
            let properties = mistake_properties(mistake, &key, talk_page(mistake.session_id));
            self.send_row(run, Table::Mistakes, &key, &properties)?;
        }
        for phrase in &data.phrases {
            let key = phrase_key(&phrase.normalized_phrase);
            let properties = phrase_properties(phrase, &key, talk_page(phrase.session_id));
            self.send_row(run, Table::Phrases, &key, &properties)?;
        }
        Ok(())
    }

    fn send_row(
        &self,
        run: &mut Run,
        table: Table,
        key: &str,
        properties: &Value,
    ) -> Result<Option<String>, NotionError> {
        match self.put_row(run, table, key, properties) {
            Ok(page_id) => Ok(Some(page_id)),
            Err(NotionError::Rejected) => {
                run.refused = true;
                Ok(None)
            }
            Err(NotionError::Gone) => {
                self.write(run.generation, |store| store.forget_kind(table.row_kind()))?;
                run.connection.set_source_id(table, None);
                self.save_run_connection(run)?;
                Err(NotionError::Gone)
            }
            Err(error) => Err(error),
        }
    }

    fn put_row(
        &self,
        run: &Run,
        table: Table,
        key: &str,
        properties: &Value,
    ) -> Result<String, NotionError> {
        let kind = table.row_kind();
        let content = fingerprint(&properties.to_string());
        let sent = self.inner.store.sent_row(kind, key)?;
        if let Some(row) = &sent {
            if row.fingerprint == content {
                return Ok(row.page_id.clone());
            }
        }
        self.check_current(run)?;
        let source = run.connection.source_id(table).ok_or(NotionError::Gone)?;
        let known = match sent {
            Some(row) => Some(row.page_id),
            None => self.inner.api.find_row(&run.token, source, key)?,
        };
        let page_id = match known {
            Some(page_id) => match self.inner.api.update_row(&run.token, &page_id, properties) {
                Ok(()) => page_id,
                Err(NotionError::Gone) => {
                    self.write(run.generation, |store| store.forget_row(kind, key))?;
                    self.check_current(run)?;
                    self.inner.api.create_row(&run.token, source, properties)?
                }
                Err(error) => return Err(error),
            },
            None => self.inner.api.create_row(&run.token, source, properties)?,
        };
        let row = SentRow {
            page_id: page_id.clone(),
            fingerprint: content,
        };
        self.write(run.generation, |store| store.save_row(kind, key, &row))?;
        Ok(page_id)
    }

    fn send_profile(&self, run: &mut Run, profile: &ProfileSummary) -> Result<(), NotionError> {
        let markdown = profile_markdown(profile);
        let content = fingerprint(&markdown);
        let page_id = run
            .connection
            .profile_page_id
            .clone()
            .ok_or(NotionError::Gone)?;
        let sent = self.inner.store.sent_row(PROFILE_KIND, PROFILE_KEY)?;
        if sent.is_some_and(|row| row.page_id == page_id && row.fingerprint == content) {
            return Ok(());
        }
        self.check_current(run)?;
        match self
            .inner
            .api
            .replace_content(&run.token, &page_id, &markdown)
        {
            Ok(()) => {
                let row = SentRow {
                    page_id,
                    fingerprint: content,
                };
                self.write(run.generation, |store| {
                    store.save_row(PROFILE_KIND, PROFILE_KEY, &row)
                })
            }
            Err(NotionError::Gone) => {
                run.connection.profile_page_id = None;
                self.save_run_connection(run)?;
                Err(NotionError::Gone)
            }
            Err(error) => Err(error),
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
