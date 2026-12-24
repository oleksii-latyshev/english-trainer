# Lock it in screen

Layout for `/lock-in/:sessionId`, the full page that drills the main mistakes of one conversation
(PRODUCT_SPEC §7.1). The shell hides the sidebar, like the wrap-up. Logic lives in
`features/mistake-run`; the route (`src/app/routes/lock-in`) passes the session id, the reason the
microphone is unavailable, the way back, which is the previous page (the Debrief it came from), and
`onRehearse`, which replaces this page with `/rehearse/:sessionId` so Back from Rehearse returns to the Debrief.

```text
LockInScreen   LockInRun: LockInHeader (title, round, round bar, Finish later)
                          + LockInStage (card of the round) or LockInSummary (Done)
```

```mermaid
sequenceDiagram
    actor Learner
    participant Debrief as Debrief summary
    participant Route as LockInRoute
    participant Screen as LockInScreen
    participant Feature as mistake-run

    Learner->>Debrief: Lock it in or Continue
    Debrief->>Route: navigate /lock-in/sessionId
    Route->>Screen: sessionId, micBlockedReason, onLeave
    Screen->>Feature: LockInRun starts or resumes the lock-in
    Learner->>Feature: five rounds (Fix it first), or Finish later
    Feature->>Route: onLeave after refreshing the offer
    Route->>Debrief: history back, the Debrief shows Continue or the done line
    opt end summary
        Learner->>Feature: Rehearse phrases
        Feature->>Route: onRehearse(sessionId)
        Route-->>Learner: replace with /rehearse/sessionId (screens/rehearse)
    end
```
