# Speaking activity flow

The activity grid on the Progress screen (as many whole weeks as fit the card, 8 to 26, always ending
with the current week) and the compact "Last 30 days" block in the sidebar of every screen. Minutes
come from the sessions saved on this Mac (`active_duration_ms` per session, text-chat sessions left
out); nothing leaves the device. The copy is neutral: no streaks, no "you missed" wording, and an
empty history shows an invitation instead of zeros. The old "This week" card of the Start screen is
gone; its minutes are one line of the sidebar block.

## Show the activity

```mermaid
sequenceDiagram
    actor Learner
    participant Screen as ProgressScreen
    participant Atom as speakingActivityAtom
    participant Service as SpeakingActivityService
    participant Ipc
    participant Command as get_speaking_activity
    participant Rust as SpeakingActivityService (Rust)
    participant Store as SessionActivityStore

    Learner->>Screen: opens Progress
    Screen->>Atom: useAtomValue (ActivityCard)
    Atom->>Service: activity
    Service->>Ipc: invoke("get_speaking_activity")
    Ipc->>Command: IPC
    Command->>Rust: overview() on a blocking thread
    Rust->>Store: active_ms_by_day(now - 190 days)
    alt database unreadable
        Store-->>Rust: SpeakingActivityError::Storage
        Command-->>Ipc: IpcError database_error
        Ipc-->>Atom: failure
        Atom-->>Screen: "could not be loaded" + Retry
    else read
        Store-->>Rust: local day, active ms (sessions grouped by local calendar day)
        Rust-->>Command: days with whole minutes, empty days dropped
        Command-->>Ipc: SpeakingActivity
        Ipc-->>Service: decoded with SpeakingActivitySchema
        Service-->>Atom: AsyncResult.Success
        Atom-->>Screen: buildActivityGrid(days, today) draws the weeks that fit the measured card width, their totals and the week bars
    end
```

## Retry

```mermaid
sequenceDiagram
    actor Learner
    participant Card as ActivityCard
    participant Atom as speakingActivityAtom

    Learner->>Card: presses Retry
    Card->>Atom: refresh
    Atom-->>Card: loading, then the grid or the same failure
```

## The sidebar block

```mermaid
sequenceDiagram
    actor Learner
    participant Block as ProgressBlock (app/shell)
    participant Activity as speakingActivityAtom
    participant Progress as progressAtom
    participant Helpers as recentActivity / progressHighlights
    participant Router

    Block->>Activity: useAtomValue
    Block->>Progress: useAtomValue
    Activity-->>Helpers: days
    Helpers-->>Block: 30 days oldest first with heat levels, minutes of this week
    Progress-->>Helpers: weekly series
    Helpers-->>Block: earliest to latest mistake rate, own words of the last four weeks
    Block-->>Learner: 10 x 3 grid (aria-hidden), three lines, named "Last 30 days"
    Learner->>Block: Progress →
    Block->>Router: navigate("/progress")
    Router-->>Learner: Progress
    Note over Block: every change of route refreshes both atoms, so a conversation that just ended shows
    Note over Block: hidden in the icon rail and in windows under 760 px high
```

The block needs the activity to show at all; the two Progress lines appear when Progress loaded.
"Words used on your own" is the sum of the last four weekly values (about 30 days) of the own-speech
series; the mistake rate is the first and the last week that had a conversation, in the ok colour
when it fell.
