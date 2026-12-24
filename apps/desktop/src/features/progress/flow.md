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
| Linking words you are adding | the active linking word and up to two done ones (`connectors`, active first), weekly uses per 100 words over the week's answers (weeks under 50 words are gaps); status "This week" or "Done <date>", and "1 of 3 conversations with it at least twice so far." for the active one. The card is absent while there are none |
| Speaking | whole minutes of `active_duration_ms` (text chat left out) and the average answer length of the wrap-up stats |
| Speaking pace | words per minute of spoken answers: the words of `turns.user_transcript` over `turns.answer_duration_ms`, summed per week and per conversation; answers under 5 seconds, typed answers (no duration) and Retell sessions are left out. Recent pace is the median of the last five conversations with a pace; the last ten are drawn conversation by conversation. The target (default 120, 60–200, stored in `pace_target`) is picked from 100 / 120 / 140 / 160; below it the card offers Retell 4/3/2 (`/retell`) |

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

## Change the pace target

```mermaid
sequenceDiagram
    actor Learner
    participant Card as PaceCard
    participant Atom as setPaceTargetAtom
    participant Service as ProgressService
    participant Command as set_pace_target
    participant Rust as ProgressService (Rust)
    participant Progress as progressAtom

    Learner->>Card: picks 100, 120, 140 or 160
    Card->>Atom: set(wordsPerMinute)
    Atom->>Service: setPaceTarget
    Service->>Command: invoke("set_pace_target", { wordsPerMinute })
    Command->>Rust: set_pace_target on a blocking thread
    alt outside 60–200
        Rust-->>Card: IpcError invalid_request, "Could not save your pace target."
    else saved
        Rust-->>Atom: ok
        Atom->>Progress: reactivity key "progress" re-reads get_progress
        Progress-->>Card: new target, offer shown or hidden
    end
```

## Practise pace

```mermaid
sequenceDiagram
    actor Learner
    participant Card as PaceCard
    participant Route as ProgressRoute
    participant Router

    Card-->>Learner: recent pace under the target, "Try Retell 4/3/2"
    Learner->>Card: Try Retell 4/3/2
    Card->>Route: onOpenRetell
    Route->>Router: navigate("/retell")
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
