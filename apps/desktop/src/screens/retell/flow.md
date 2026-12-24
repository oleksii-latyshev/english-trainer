# Retell screen flow

`/retell` is opened from the Retell 4/3/2 tile under Other practice on the Start screen. It is not a sidebar entry; the
Talk entry stays highlighted. The screen puts Eva on top, centred, and composes the `retell-drill`
feature below her. The app route passes in why the microphone is unavailable (an open conversation
or busy audio) and where to go afterwards.

```text
RetellScreen
  header          Eva, "Retell 4/3/2"
  RetellDrill     prompt and Begin round 1, then the countdown of each round, then the result card
```

```mermaid
sequenceDiagram
    actor Learner
    participant Start as TalkStartScreen
    participant Route as RetellRoute
    participant Screen as RetellScreen
    participant Drill as RetellDrill

    Learner->>Start: Start retelling
    Start->>Route: onOpenRetell
    Route->>Screen: navigate("/retell")
    Screen->>Drill: micBlockedReason, onOpenDebrief, onLeave
    alt Review round 3
        Drill->>Route: onOpenDebrief(sessionId)
        Route-->>Learner: /conversations/$sessionId
    else Done or Back to Talk
        Drill->>Route: onLeave
        Route-->>Learner: /
    end
```
