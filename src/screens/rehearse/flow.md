# Rehearse screen

Layout for `/rehearse` and `/rehearse/:sessionId`, the full page where the learner drills the
phrases of a conversation one at a time: learn it, fill it in, say it (PRODUCT_SPEC §7.2). The shell
hides the sidebar, like the Lock it in page. Logic lives in `features/phrase-drill` (`DrillRun`);
the route (`src/app/routes/rehearse`) reads the optional session id, passes the reason the
microphone is unavailable and goes back to the previous page when the learner leaves.

```text
RehearseScreen   DrillRun: DrillHeader (title, phrase and step, step bar, Finish later)
                           + Eva with her bubble + DrillStage (Learn it, Fill it in or Say it)
                           or DrillSummary (Done)
                           or DrillWaiting (preparing, failed, empty)
```

```mermaid
sequenceDiagram
    actor Learner
    participant Entry as Lock it in summary, Debrief card or Start card
    participant Route as RehearseRoute
    participant Screen as RehearseScreen
    participant Feature as phrase-drill

    Learner->>Entry: Rehearse phrases
    alt after Lock it in
        Entry->>Route: navigate /rehearse/sessionId
    else Start card
        Entry->>Route: navigate /rehearse
    end
    Route->>Screen: sessionId or null, micBlockedReason, onLeave
    Screen->>Feature: DrillRun opens the drill
    Learner->>Feature: three steps per phrase, or Finish later
    Feature->>Route: onLeave
    Route-->>Learner: history back
```
