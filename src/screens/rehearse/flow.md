# Rehearse screen

Layout for `/rehearse` and `/rehearse/:sessionId`, the full page where the learner says their own
better answers again with fading cues (PRODUCT_SPEC §7.2). The shell hides the sidebar, like the
Lock it in page. Logic lives in `features/say-better` (`RehearseRun`); the route
(`src/app/routes/rehearse`) reads the optional session id, passes the reason the microphone is
unavailable and goes back to the previous page when the learner leaves.

```text
RehearseScreen   RehearseRun: RehearseHeader (title, answer and pass, pass bar, Finish later)
                              + RehearseStage (Eva, the question, the card of the pass)
                              or RehearseSummary (Done)
```

```mermaid
sequenceDiagram
    actor Learner
    participant Entry as Lock it in summary, Debrief card or Start card
    participant Route as RehearseRoute
    participant Screen as RehearseScreen
    participant Feature as say-better

    Learner->>Entry: Rehearse answers
    alt after Lock it in
        Entry->>Route: navigate /rehearse/sessionId
    else Start card
        Entry->>Route: navigate /rehearse
    end
    Route->>Screen: sessionId or null, micBlockedReason, onLeave
    Screen->>Feature: RehearseRun starts the rehearsal
    Learner->>Feature: three passes per answer, or Finish later
    Feature->>Route: onLeave
    Route-->>Learner: history back
```
