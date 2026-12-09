# Planning pause

An opt-in 20 second pause after Eva finishes speaking, with the four-part answer frame on screen.
The pause starts only after the reply has ended, so it never delays Eva. The timer, the pause state
and the rules live in `core/practice-turn`; this feature shows the panel. `screens/talk` mounts
`PlanningPause` above the composer.

## Pause after a reply

```mermaid
sequenceDiagram
    actor Learner
    participant Panel as PlanningPause
    participant Auto as autoListenAtom (core/practice-turn)
    participant Pause as planning-pause model
    participant Capture as core/answer-capture

    Auto->>Auto: Eva's reply ended, auto-listen would start
    alt planning pause on and not mistake practice
        Auto->>Pause: beginPlanningPause
        Pause-->>Panel: start and 20 s countdown set, planningAtom true
        Panel-->>Learner: "Plan your answer", countdown, four-step frame
    else off
        Auto->>Capture: startListening (auto)
    end
    alt the 20 seconds pass
        Pause->>Pause: tick reaches 0, endPlanningPause
    else Learner presses Speak now
        Learner->>Panel: Speak now
        Panel->>Pause: endPlanningPause
    end
    Pause-->>Panel: pause cleared, planningAtom false
    Pause->>Capture: startListening (auto) when auto-listen is on and the turn is ready
```

## Cancel the pause

```mermaid
sequenceDiagram
    actor Learner
    participant Pause as planning-pause model
    participant Capture as core/answer-capture

    alt Learner starts recording by hand, or sends an answer
        Capture-->>Pause: capture is busy or a new reply generation starts
    else the session changes
        Pause->>Pause: stageResetAtom calls cancelPlanningPause
    end
    Pause-->>Pause: pause cleared, planningAtom false, nothing starts listening
```
