use super::*;
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::mpsc,
    thread,
};

const SECRET: &str = "ntn_test_secret_value";

fn token() -> NotionToken {
    NotionToken::parse(SECRET).unwrap()
}

fn fake_server(responses: Vec<(u16, String)>) -> (HttpNotionApi, mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for (status, body) in responses {
            let (mut stream, _) = listener.accept().unwrap();
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                if stream.read(&mut byte).unwrap() == 0 {
                    break;
                }
                head.push(byte[0]);
            }
            let head = String::from_utf8_lossy(&head).into_owned();
            let length = head
                .lines()
                .find_map(|line| {
                    line.to_ascii_lowercase()
                        .strip_prefix("content-length:")
                        .map(str::to_owned)
                })
                .and_then(|value| value.trim().parse::<usize>().ok())
                .unwrap_or(0);
            let mut request_body = vec![0u8; length];
            stream.read_exact(&mut request_body).unwrap();
            sender
                .send(format!("{head}{}", String::from_utf8_lossy(&request_body)))
                .unwrap();
            write!(
                stream,
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\nretry-after: 0\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
    });
    (HttpNotionApi::at(&base_url, Duration::ZERO), receiver)
}

#[test]
fn requests_carry_the_token_and_version() {
    let (api, requests) = fake_server(vec![(200, r#"{"bot":{"workspace_name":"Mine"}}"#.into())]);
    assert_eq!(api.workspace_name(&token()).unwrap(), "Mine");
    let request = requests.recv().unwrap().to_ascii_lowercase();
    assert!(request.starts_with("get /v1/users/me "));
    assert!(request.contains(&format!("authorization: bearer {SECRET}")));
    assert!(request.contains("notion-version: 2026-12-01"));
}

#[test]
fn search_follows_the_cursor_and_reads_pages() {
    let first = r#"{"results":[{"id":"a","parent":{"type":"workspace"},"properties":{"title":{"type":"title","title":[{"plain_text":"Eng"},{"plain_text":"lish"}]}}}],"has_more":true,"next_cursor":"next"}"#;
    let second = r#"{"results":[{"id":"b","in_trash":true},{"id":"c","parent":{"type":"data_source_id","data_source_id":"d"}}],"has_more":false,"next_cursor":null}"#;
    let (api, requests) = fake_server(vec![(200, first.into()), (200, second.into())]);
    let pages = api.shared_pages(&token()).unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[0].title, "English");
    assert!(pages[1].is_inside_database);
    requests.recv().unwrap();
    assert!(requests
        .recv()
        .unwrap()
        .contains(r#""start_cursor":"next""#));
}

#[test]
fn folder_entries_are_its_live_pages_and_databases() {
    let first = r#"{"results":[{"id":"d","type":"child_database","child_database":{"title":"Talks"}},{"id":"x","type":"paragraph","paragraph":{}}],"has_more":true,"next_cursor":"next"}"#;
    let second = r#"{"results":[{"id":"old","type":"child_database","in_trash":true,"child_database":{"title":"Talks"}},{"id":"p","type":"child_page","child_page":{"title":"My English"}}],"has_more":false,"next_cursor":null}"#;
    let database = r#"{"id":"d","data_sources":[{"id":"source"}]}"#;
    let (api, requests) = fake_server(vec![
        (200, first.into()),
        (200, second.into()),
        (200, database.into()),
    ]);
    let entries = api.folder_entries(&token(), "folder").unwrap();
    let ids: Vec<&str> = entries.iter().map(|entry| entry.id.as_str()).collect();
    assert_eq!(ids, ["d", "p"]);
    assert_eq!(
        api.data_source_of(&token(), "d").unwrap().as_deref(),
        Some("source")
    );
    requests.recv().unwrap();
    assert!(requests.recv().unwrap().contains("start_cursor=next"));
}

#[test]
fn a_rate_limit_is_retried_and_then_reported() {
    let limited = (429, "{}".to_owned());
    let (api, requests) = fake_server(vec![
        limited.clone(),
        (200, r#"{"id":"page"}"#.into()),
        limited.clone(),
        (529, "{}".into()),
        limited,
    ]);
    assert_eq!(
        api.create_row(&token(), "source", &json!({})).unwrap(),
        "page"
    );
    assert!(matches!(
        api.create_row(&token(), "source", &json!({})),
        Err(NotionError::RateLimited)
    ));
    assert_eq!(requests.try_iter().count(), 5);
}

#[test]
fn failures_map_by_status_and_never_carry_the_response_body() {
    let (api, _requests) = fake_server(vec![
        (401, "secret body".into()),
        (403, "secret body".into()),
        (404, "secret body".into()),
        (400, r#"{"message":"body failed validation"}"#.into()),
        (
            400,
            r#"{"message":"Can't edit page that is archived."}"#.into(),
        ),
        (500, "secret body".into()),
    ]);
    let update = || api.update_row(&token(), "page", &json!({}));
    assert!(matches!(update(), Err(NotionError::TokenRejected)));
    assert!(matches!(update(), Err(NotionError::MissingCapability)));
    assert!(matches!(update(), Err(NotionError::Gone)));
    let rejected = update().unwrap_err();
    assert!(matches!(rejected, NotionError::Rejected));
    assert!(!rejected.to_string().contains("validation"));
    assert!(matches!(update(), Err(NotionError::Gone)));
    assert!(matches!(update(), Err(NotionError::Server)));
}
