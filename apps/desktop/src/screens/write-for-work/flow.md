# Write for work screen flow

`/write-for-work` is opened from the Write for work tile under Other practice on the Start screen. It
is not a sidebar entry; the Talk entry stays highlighted. The screen composes the `work-writing`
feature, which draws the header with Write, Check and Say it, Eva small on top with one line, and the
current step. The app route passes in why the microphone is unavailable (an open conversation or
busy audio) and where to go afterwards.

```text
WriteForWorkScreen
  WorkWritingRun   header, Eva with a line, then one of: kinds, write, checking, feedback, say, done
```

```mermaid
sequenceDiagram
    actor Learner
    participant Start as TalkStartScreen
    participant Route as WriteForWorkRoute
    participant Screen as WriteForWorkScreen
    participant Run as WorkWritingRun

    Learner->>Start: Open Write for work
    Start->>Route: onOpenWriteForWork
    Route->>Screen: navigate("/write-for-work")
    Screen->>Run: micBlockedReason, onLeave
    alt Back to Start on the list of kinds
        Run->>Route: onLeave
        Route-->>Learner: /
    else Finish later or Done
        Run-->>Learner: the list of kinds again, the run is dropped
    end
```
