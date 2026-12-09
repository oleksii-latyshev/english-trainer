# Progress screen flow

`/progress` has its own sidebar entry, between Memory and Settings, so it stays reachable when Show
growth hides Eva's growth card. The screen composes the `progress` feature and the `speaking-activity` grid; the sidebar's "Last 30 days" block has a Progress → that opens it too; the numbers come from
Rust. Navigation is locked while recording or a reply runs, like every other sidebar entry.

```
ProgressScreen
  ProgressSection   heading, eight-week note, Mistakes, Words in your own speech, Speaking, Speaking pace, Everyday words
  ActivityCard      the speaking-activity grid (moved here from the Start screen)
```

```mermaid
sequenceDiagram
    actor Learner
    participant Shell as AppShell
    participant Router
    participant Screen as ProgressScreen

    Learner->>Shell: picks Progress
    alt navigation locked (recording or reply running)
        Shell-->>Learner: nothing happens, the entry is disabled
    else free
        Shell->>Router: navigate("/progress")
        Router->>Screen: render ProgressSection
    end
    Learner->>Screen: Try Retell 4/3/2 (pace under target)
    Screen->>Router: onOpenRetell, navigate("/retell")
    Learner->>Shell: picks Talk, Memory or Settings
    Shell->>Router: navigate away
```
