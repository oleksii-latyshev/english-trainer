# Check-in core

The typed boundary to the `check_in` Rust context, shared by the menu-bar panel and Settings ›
Check-ins. Rust owns the rules (today's construction, the due focus rule, the nudge schedule, quiet
hours, snoozing, saving a used phrase to Memory); this module calls the commands, decodes the answers
with the schemas in `core/ipc/schemas/check-in.ts` (checked against the generated bindings) and
keeps one overview atom in sync.

## Read the overview, change settings

```mermaid
sequenceDiagram
    participant Consumer as panel home or Settings
    participant Overview as checkInOverviewAtom
    participant Service as CheckInService
    participant Rust as get_check_in_overview
    participant Save as saveCheckInSettingsAtom

    Consumer->>Overview: read
    Overview->>Service: overview
    Service->>Rust: invoke (blocking thread)
    Rust-->>Overview: settings, today's construction, focus rule or null, snoozed until or null
    Consumer->>Save: settings
    Save->>Service: saveSettings
    Service->>Rust: save_check_in_settings
    alt valid
        Rust-->>Save: CheckInSettings
        Save->>Overview: refreshed through the check-in reactivity key
    else out of range
        Rust-->>Save: IpcError, the settings stay as they were
    end
```

## After a completed check-in

`finishCheckInAtom` calls `finish_check_in`: Rust resets the nudge interval, withdraws a shown
notification and clears the menu-bar dot. A missed nudge is never counted; there is nothing to catch
up on. The panel's own commands (`hide_check_in_panel`, `snooze_check_ins`, `try_construction`,
`self_talk_check_in`, `next_say_it_prompt`, `answer_say_it_prompt`, `open_in_main_window`) are on `CheckInService` and are called by the panel feature.

## Open a page from the panel

```mermaid
sequenceDiagram
    participant Panel as panel window
    participant Rust as open_in_main_window
    participant Main as main window
    participant Listener as openRequestsListenerAtom
    participant Request as openRequestAtom
    participant App as App (useOpenInApp)
    participant Router

    Panel->>Rust: path (Debrief, Settings › Check-ins) or none
    Rust->>Rust: hide the panel, show or recreate the main window
    Rust-->>Main: event check-in-open-in-app with the path
    Main->>Listener: IpcEvents.listen decodes a string
    Listener->>Request: { path, id + 1 }
    Request->>App: effect
    App->>Router: history.push(path)
```
