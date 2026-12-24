use crate::notion_export::{
    domain::{FolderEntry, FolderEntryKind, NotionToken, SharedPage},
    error::NotionError,
    ports::NotionApi,
};
use reqwest::blocking::{Client, RequestBuilder, Response};
use reqwest::{Method, StatusCode};
use serde_json::{json, Value};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

const BASE_URL: &str = "https://api.notion.com";
const NOTION_VERSION: &str = "2026-12-01";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const MIN_INTERVAL: Duration = Duration::from_millis(400);
const MAX_ATTEMPTS: u32 = 3;
const MAX_RETRY_WAIT_SECONDS: u64 = 60;
const PAGE_SIZE: u32 = 100;
const OVERLOADED: u16 = 529;

pub struct HttpNotionApi {
    base_url: String,
    min_interval: Duration,
    client: OnceLock<Client>,
    last_request: Mutex<Option<Instant>>,
}

impl HttpNotionApi {
    pub fn new() -> Self {
        Self::at(BASE_URL, MIN_INTERVAL)
    }

    fn at(base_url: &str, min_interval: Duration) -> Self {
        Self {
            base_url: base_url.to_owned(),
            min_interval,
            client: OnceLock::new(),
            last_request: Mutex::new(None),
        }
    }

    fn client(&self) -> Result<&Client, NotionError> {
        if let Some(client) = self.client.get() {
            return Ok(client);
        }
        let client = Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(|_| NotionError::Unreachable)?;
        Ok(self.client.get_or_init(|| client))
    }

    fn wait_for_turn(&self) {
        let mut last = self
            .last_request
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(wait) = last.and_then(|at| self.min_interval.checked_sub(at.elapsed())) {
            std::thread::sleep(wait);
        }
        *last = Some(Instant::now());
    }

    fn request(
        &self,
        token: &NotionToken,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<RequestBuilder, NotionError> {
        let request = self
            .client()?
            .request(method, format!("{}{path}", self.base_url))
            .bearer_auth(token.expose())
            .header("Notion-Version", NOTION_VERSION);
        Ok(match body {
            Some(body) => request.json(body),
            None => request,
        })
    }

    fn send(
        &self,
        token: &NotionToken,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, NotionError> {
        for attempt in 1..=MAX_ATTEMPTS {
            self.wait_for_turn();
            let response = self
                .request(token, method.clone(), path, body)?
                .send()
                .map_err(|_| NotionError::Unreachable)?;
            let status = response.status();
            if status.is_success() {
                return response.json().map_err(|_| NotionError::Server);
            }
            if status != StatusCode::TOO_MANY_REQUESTS && status.as_u16() != OVERLOADED {
                return Err(failure(response));
            }
            let wait = retry_after_seconds(&response);
            if attempt == MAX_ATTEMPTS || wait > MAX_RETRY_WAIT_SECONDS {
                break;
            }
            std::thread::sleep(Duration::from_secs(wait));
        }
        Err(NotionError::RateLimited)
    }

    fn search_pages(&self, token: &NotionToken) -> Result<Vec<Value>, NotionError> {
        let mut results = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let mut body = json!({
                "filter": {"property": "object", "value": "page"},
                "page_size": PAGE_SIZE,
            });
            if let Some(cursor) = &cursor {
                body["start_cursor"] = json!(cursor);
            }
            let mut answer = self.send(token, Method::POST, "/v1/search", Some(&body))?;
            if let Some(Value::Array(found)) = answer.get_mut("results").map(Value::take) {
                results.extend(found);
            }
            cursor = answer["next_cursor"].as_str().map(str::to_owned);
            if answer["has_more"] != true || cursor.is_none() {
                return Ok(results);
            }
        }
    }
}

fn retry_after_seconds(response: &Response) -> u64 {
    response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(1)
}

fn is_trashed_page_refusal(body: &Value) -> bool {
    body["message"]
        .as_str()
        .is_some_and(|message| message.contains("archived") || message.contains("in_trash"))
}

fn failure(response: Response) -> NotionError {
    match response.status() {
        StatusCode::UNAUTHORIZED => NotionError::TokenRejected,
        StatusCode::FORBIDDEN => NotionError::MissingCapability,
        StatusCode::NOT_FOUND => NotionError::Gone,
        status if status.is_server_error() => NotionError::Server,
        _ => match response.json::<Value>() {
            Ok(body) if is_trashed_page_refusal(&body) => NotionError::Gone,
            _ => NotionError::Rejected,
        },
    }
}

fn plain_text(parts: &Value) -> String {
    parts
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|part| part["plain_text"].as_str())
        .collect()
}

fn page_title(page: &Value) -> String {
    page["properties"]
        .as_object()
        .into_iter()
        .flat_map(|properties| properties.values())
        .find(|property| property["type"] == "title")
        .map(|property| plain_text(&property["title"]))
        .unwrap_or_default()
}

fn parent_page_id(parent: &Value) -> Option<String> {
    parent["page_id"].as_str().map(str::to_owned)
}

fn is_trashed(object: &Value) -> bool {
    object["in_trash"] == true || object["archived"] == true
}

fn shared_page(page: &Value) -> Option<SharedPage> {
    Some(SharedPage {
        id: page["id"].as_str()?.to_owned(),
        title: page_title(page),
        parent_page_id: parent_page_id(&page["parent"]),
        is_inside_database: matches!(
            page["parent"]["type"].as_str(),
            Some("data_source_id" | "database_id")
        ),
    })
}

fn folder_entry(block: &Value) -> Option<FolderEntry> {
    let kind = match block["type"].as_str()? {
        "child_page" => FolderEntryKind::Page,
        "child_database" => FolderEntryKind::Database,
        _ => return None,
    };
    let content = match kind {
        FolderEntryKind::Page => &block["child_page"],
        FolderEntryKind::Database => &block["child_database"],
    };
    Some(FolderEntry {
        id: block["id"].as_str()?.to_owned(),
        title: content["title"].as_str()?.to_owned(),
        kind,
    })
}

fn id_of(object: &Value) -> Result<String, NotionError> {
    object["id"]
        .as_str()
        .map(str::to_owned)
        .ok_or(NotionError::Server)
}

impl NotionApi for HttpNotionApi {
    fn workspace_name(&self, token: &NotionToken) -> Result<String, NotionError> {
        let me = self.send(token, Method::GET, "/v1/users/me", None)?;
        Ok(me["bot"]["workspace_name"]
            .as_str()
            .unwrap_or("Notion")
            .to_owned())
    }

    fn shared_pages(&self, token: &NotionToken) -> Result<Vec<SharedPage>, NotionError> {
        Ok(self
            .search_pages(token)?
            .iter()
            .filter(|page| !is_trashed(page))
            .filter_map(shared_page)
            .collect())
    }

    fn folder_entries(
        &self,
        token: &NotionToken,
        folder_id: &str,
    ) -> Result<Vec<FolderEntry>, NotionError> {
        let first_page = format!("/v1/blocks/{folder_id}/children?page_size={PAGE_SIZE}");
        let mut entries = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let path = match &cursor {
                Some(cursor) => format!("{first_page}&start_cursor={cursor}"),
                None => first_page.clone(),
            };
            let answer = self.send(token, Method::GET, &path, None)?;
            entries.extend(
                answer["results"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|block| !is_trashed(block))
                    .filter_map(folder_entry),
            );
            cursor = answer["next_cursor"].as_str().map(str::to_owned);
            if answer["has_more"] != true || cursor.is_none() {
                return Ok(entries);
            }
        }
    }

    fn data_source_of(
        &self,
        token: &NotionToken,
        database_id: &str,
    ) -> Result<Option<String>, NotionError> {
        let path = format!("/v1/databases/{database_id}");
        match self.send(token, Method::GET, &path, None) {
            Ok(database) if !is_trashed(&database) => id_of(&database["data_sources"][0]).map(Some),
            Ok(_) | Err(NotionError::Gone) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn create_database(
        &self,
        token: &NotionToken,
        folder_id: &str,
        title: &str,
        properties: &Value,
    ) -> Result<String, NotionError> {
        let body = json!({
            "parent": {"type": "page_id", "page_id": folder_id},
            "title": [{"text": {"content": title}}],
            "initial_data_source": {"properties": properties},
        });
        let database = self.send(token, Method::POST, "/v1/databases", Some(&body))?;
        id_of(&database["data_sources"][0])
    }

    fn create_child_page(
        &self,
        token: &NotionToken,
        folder_id: &str,
        title: &str,
    ) -> Result<String, NotionError> {
        let body = json!({
            "parent": {"type": "page_id", "page_id": folder_id},
            "properties": {"title": {"title": [{"text": {"content": title}}]}},
        });
        id_of(&self.send(token, Method::POST, "/v1/pages", Some(&body))?)
    }

    fn replace_content(
        &self,
        token: &NotionToken,
        page_id: &str,
        markdown: &str,
    ) -> Result<(), NotionError> {
        let body = json!({
            "type": "replace_content",
            "replace_content": {"new_str": markdown},
        });
        let path = format!("/v1/pages/{page_id}/markdown");
        self.send(token, Method::PATCH, &path, Some(&body))
            .map(|_| ())
    }

    fn find_row(
        &self,
        token: &NotionToken,
        data_source_id: &str,
        key: &str,
    ) -> Result<Option<String>, NotionError> {
        let body = json!({
            "filter": {"property": "Key", "rich_text": {"equals": key}},
            "page_size": 1,
        });
        let path = format!("/v1/data_sources/{data_source_id}/query");
        let answer = self.send(token, Method::POST, &path, Some(&body))?;
        Ok(answer["results"][0]["id"].as_str().map(str::to_owned))
    }

    fn create_row(
        &self,
        token: &NotionToken,
        data_source_id: &str,
        properties: &Value,
    ) -> Result<String, NotionError> {
        let body = json!({
            "parent": {"data_source_id": data_source_id},
            "properties": properties,
        });
        id_of(&self.send(token, Method::POST, "/v1/pages", Some(&body))?)
    }

    fn update_row(
        &self,
        token: &NotionToken,
        page_id: &str,
        properties: &Value,
    ) -> Result<(), NotionError> {
        let body = json!({ "properties": properties });
        let path = format!("/v1/pages/{page_id}");
        self.send(token, Method::PATCH, &path, Some(&body))
            .map(|_| ())
    }
}

#[cfg(test)]
#[path = "http_api_tests.rs"]
mod tests;
