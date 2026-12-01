# Say it better data flow

`SayBetterService` reads the `say_better` context: how many earlier answers are due, a run of up to
five cards, and the result of one spoken second try (the run flow is `features/say-better/flow.md`).
`startRehearsal` and `answerRehearsal` serve Rehearse (`features/say-better/flow.md`). `dueSayBetterCountAtom` is added to the Mistakes badge by the shell. The count reloads on the
`SAY_BETTER` reactivity key, which the feature invalidates after each answer.

```mermaid
sequenceDiagram
    participant Shell as AppShell
    participant Atoms as dueSayBetterCountAtom
    participant Service as SayBetterService
    participant Ipc as Ipc
    participant Rust as say_better commands

    Shell->>Atoms: sidebar badge
    Atoms->>Service: overview
    Service->>Ipc: get_say_better_overview
    Ipc->>Rust: invoke
    Rust-->>Atoms: due_count (earlier sessions only)
    Note over Atoms: SAY_BETTER invalidated after an answer, count read again
    alt unreadable or undecodable
        Service-->>Atoms: IpcError or IpcDecodeError, count stays 0
    end
```
