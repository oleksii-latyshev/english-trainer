# Mistakes data flow

`MistakesService` reads the mistakes context: the groups by rule, one mistake with its lesson, a
rule card, the two actions archive and retry lesson, and the practice run commands (start, read,
answer, check, retry check, finish; the run flow is `features/mistake-run/flow.md`) and the Lock it in
commands (`get_lock_in` for the offer, `start_lock_in`, `answer_lock_in`, `show_lock_in_answer` for Show me in the
Fix it round; `lockInOfferAtom` reloads on `MISTAKES`) plus the Debrief's Fix it yourself first
(`get_debrief_self_fix`, `answer_debrief_self_fix`, used by `features/coaching-note`).
`usualRulesAtom` lists the rules that hold two or more mistakes; Talk it through, the Memory card
and the Start card read it. Atoms reload on the `MISTAKES`
reactivity key; `mistakesUpdatesAtom` (mounted by the shell) turns each `mistakes-updated` event
into that invalidation, so the sidebar badge, the list and an open card follow the background
lessons.

```mermaid
sequenceDiagram
    participant Shell as AppShell
    participant Atoms as mistakesUpdatesAtom / mistakeGroupsAtom / mistakeDetailAtom
    participant Service as MistakesService
    participant Ipc as Ipc / IpcEvents
    participant Rust as mistakes commands
    participant Worker as lesson worker

    Shell->>Atoms: mount mistakesUpdatesAtom
    Atoms->>Service: updates (listen mistakes-updated)
    Atoms->>Service: groups
    Service->>Ipc: list_mistake_groups
    Ipc->>Rust: list_mistake_groups
    Rust-->>Atoms: groups and due_count (sidebar badge)
    Worker-->>Ipc: mistakes-updated
    Ipc-->>Service: event decoded with Schema
    Service-->>Atoms: invalidate MISTAKES
    Atoms->>Service: groups, detail again
    alt unreadable or undecodable
        Service-->>Atoms: IpcError or IpcDecodeError
    end
```
