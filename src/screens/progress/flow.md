# Progress screen flow

`/progress` has its own sidebar entry, between Memory and Settings, so it stays reachable when Show
growth hides Eva's growth card. The screen only composes the `progress` feature; the numbers come from
Rust. Navigation is locked while recording or a reply runs, like every other sidebar entry.

```
ProgressScreen
  ProgressSection   heading, eight-week note, Mistakes, Words in your own speech, Speaking, Everyday words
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
    Learner->>Shell: picks Talk, Memory or Settings
    Shell->>Router: navigate away
```
