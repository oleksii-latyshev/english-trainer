# Progress flow

The Progress screen (`/progress`, sidebar entry) shows how the last eight calendar weeks (Monday
first, the current one included) compare. Everything is counted in Rust from the sessions saved on
this Mac (`get_progress`, context `progress`); there is no AI call and nothing leaves the device. The
feature only words the numbers; `progressHighlights` gives the sidebar's "Last 30 days" block its two lines. Copy is calm: no levels, no scores, no streaks, no "you missed" text.

| Block | Source |
| :--- | :--- |
| Mistakes per 100 words | `mistake_occurrences` of finished conversations over the words in their answers; the per-100 maths is the habit rate of `learning/habits.rs` |
| Easier lately, Still comes back | the rule with the largest drop between the first and last four weeks (at least 2 earlier mistakes), and the rule seen in most weeks (at least 3), each with one real wording and its more natural form; Easier lately shows a Before / After pair when a later answer of the learner's own used the rule correctly (a coached answer Eva steered toward the rule with no mistake of it, else a passed spoken rule-practice attempt), else the more natural form |
| Words in your own speech | taken phrases the usage review saw used without help (`independent_sessions_by_phrase`), per week; the latest three |
| Everyday words | the top three habit words of `top_habits`, weekly rate via `Habit::rate_in` (weeks under 50 words are gaps) |
| Phrases you lean on | the active crutch phrase and up to two done ones (`crutches`, active first), weekly uses per 100 words over the week's answers (weeks under 50 words are gaps); status "This week" or "Done <date>", and the calm conversations so far for the active one. The card is absent while there are none |
| Speaking | whole minutes of `active_duration_ms` (text chat left out) and the average answer length of the wrap-up stats |

A week without a finished conversation is a gap in every line, never a zero.

## Show the progress

```mermaid
sequenceDiagram
    actor Learner
    participant Nav as Sidebar
    participant Router
    participant Screen as ProgressScreen
    participant Atom as progressAtom
    participant Service as ProgressService
    participant Ipc
    participant Command as get_progress
    participant Rust as ProgressService (Rust)
    participant Store as SessionProgressStore

    Learner->>Nav: Progress
    Nav->>Router: navigate("/progress")
    Router->>Screen: render ProgressSection
    Screen->>Atom: useAtomValue
    Atom->>Service: progress
    Service->>Ipc: invoke("get_progress")
    Ipc->>Command: IPC
    Command->>Rust: progress() on a blocking thread
    Rust->>Store: read(now)
    alt database unreadable
        Store-->>Rust: ProgressError::Storage
        Command-->>Ipc: IpcError database_error
        Ipc-->>Atom: failure
        Atom-->>Screen: "could not be loaded" + Retry
    else read
        Store-->>Rust: weeks, sessions with answers, mistakes with rules, own uses
        Rust-->>Command: Progress (series of eight weeks, null for gaps)
        Command-->>Ipc: Progress
        Ipc-->>Service: decoded with ProgressSchema
        Service-->>Atom: AsyncResult.Success
        Atom-->>Screen: cards with sparklines, gaps drawn as quiet dots
    end
```

## Retry

```mermaid
sequenceDiagram
    actor Learner
    participant Section as ProgressSection
    participant Atom as progressAtom

    Learner->>Section: presses Retry
    Section->>Atom: refresh
    Atom-->>Section: loading, then the cards or the same failure
```
