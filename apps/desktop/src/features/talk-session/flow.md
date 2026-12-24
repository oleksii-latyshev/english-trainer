# Talk session

The header of the Talk screen. The session itself (state, start, finish, stage changes, clock) lives
in `core/practice-session`; this feature shows it.

## Clock

The session clock lives in `core/practice-session` (`sessionClockAtom`); the Talk screen mounts it with
`useSessionClock`.

## Header progress

The header shows `mm:ss of mm:ss · mode` with a progress bar when the session has a suggested length,
and only `mm:ss · mode` without a bar when it has none (No limit). Usual-mistake practice shows its
question count instead. A role-play shows its title with "Eva plays <role>" under it and
"Step 2 of 4" (then "Role-play complete"). `RolePlayBrief` is the card above the dialogue with the
situation, the goal and the goal points; it is read from the session and never changes during it.

## Header actions

```mermaid
sequenceDiagram
    actor Learner
    participant Header as SessionHeader
    participant Atoms as core/practice-session and core/practice-turn
    participant Rust as conversation commands

    Learner->>Header: Finish, Review writing, Review speaking
    Header->>Atoms: finishPracticeAtom or transitionPhaseAtom
    Atoms->>Rust: finish_practice_session or transition_practice_phase
    Learner->>Header: Pause, Resume
    Header->>Atoms: pauseMicrophone (also stops Eva) or resumeMicrophone
    Note over Header: Pause explains itself when it cannot act (recording, transcribing, Eva replying)
```
