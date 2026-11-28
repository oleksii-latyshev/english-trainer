# Say it better screen

Layout for `/mistakes/say-better`. Logic lives in `features/say-better`; the route
(`src/app/routes/mistakes`) passes the reason the microphone is unavailable and the way back. The
Mistakes screen starts it with the second primary action, Say it better.

```text
SayBetterScreen   RunHeader (progress, End review) + RunBody (one card, then the summary)
```

```mermaid
sequenceDiagram
    actor Learner
    participant Mistakes as MistakesScreen
    participant Route as SayBetterRoute
    participant Screen as SayBetterScreen
    participant Feature as say-better

    Learner->>Mistakes: Say it better
    Mistakes->>Route: navigate /mistakes/say-better
    Route->>Screen: micBlockedReason, onLeave
    Screen->>Feature: composes header and body
    Learner->>Feature: Back to Mistakes
    Feature->>Route: onLeave, navigate /mistakes
```
