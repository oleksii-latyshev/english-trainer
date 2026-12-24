# Notion export

Settings › Notion connects the learner's own Notion connection and sends mistakes, phrases, finished
talks and a "My English" page one way into the single page that connection can see. The token is
sealed in `notion-token.enc`; Rust owns every rule (`src-tauri/src/notion_export`).

## Connect and disconnect

```mermaid
sequenceDiagram
    actor Learner
    participant Card as NotionSettings
    participant Atoms
    participant Command as notion_export commands
    participant Service as NotionService (Rust)
    participant Notion

    Learner->>Card: pastes the token, presses Connect
    Card->>Atoms: connect(token)
    Atoms->>Command: connect_notion
    Command->>Service: connect on a blocking thread
    Service->>Notion: users/me, search pages
    alt bad token, no page or several pages
        Command-->>Atoms: IpcError with what to fix
        Atoms-->>Card: error block, the draft stays
    else one page
        Service->>Service: seal the token, save the connection, ask for a sync
        Atoms->>Command: get_notion_status
        Atoms-->>Card: page name, workspace, syncing
    end
    Learner->>Card: presses Disconnect
    Card->>Atoms: disconnect
    Atoms->>Command: disconnect_notion
    Service->>Service: remove the token and the local record, leave Notion as it is
```

## Sync

A background thread syncs 30 seconds after start, then every 15 minutes, and when Sync now or Connect
asks. Conversations never call or wait for it. While a sync runs, the card reads the status again
every 1.5 seconds.

```mermaid
sequenceDiagram
    participant Thread as notion-sync thread
    participant Service as NotionService (Rust)
    participant Db as SQLite
    participant Notion

    Thread->>Service: sync_once
    opt databases or My English not known yet
        Service->>Notion: search, reuse by title inside the page, else create
    end
    Service->>Db: read talks, mistakes, phrases, profile
    loop talks, then mistakes and phrases
        Service->>Db: last sent fingerprint
        alt unchanged
            Service->>Service: skip
        else changed
            Service->>Notion: find by Key, then update or create
            Service->>Db: page id and fingerprint
        end
    end
    Service->>Notion: replace My English when its text changed
    alt failed
        Service->>Db: last error
    else done
        Service->>Db: last sync time
    end
```

A disconnect or a new connect during a sync stops it before its next write.
