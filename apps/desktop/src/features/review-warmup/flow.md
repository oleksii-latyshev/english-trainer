# Review warm-up flow

The warm-up line under the Talk button: one switch, "Warm up with 2 due phrases first", shown when
the mode is Speak and a phrase is due. Memory and its due badge are in the sidebar. The review itself is `features/spoken-review` (F10),
shown by `screens/spoken-review`; this feature only decides whether to start it first.

## Warm up before the conversation

```mermaid
sequenceDiagram
    actor Learner
    participant Card as WarmupLine
    participant Screen as TalkStartScreen
    participant Rule as startsWithWarmup
    participant App as TalkStartRoute (app layer)
    participant Review as SpokenReviewScreen (F10)

    Learner->>Card: switches the warm-up on
    Card->>Screen: onWarmupFirstChange(true)
    Learner->>Screen: Talk to Eva
    Screen->>Rule: mode, next due phrase, warmupFirst
    alt spoken mode, a phrase is due, warm-up chosen
        Rule-->>Screen: true
        Screen->>App: onStartWarmup(options)
        App->>Review: begin(warmup), shows the review with the options kept
        Learner->>Review: ends or skips the warm-up
        Review->>App: starts the conversation once with the kept options
    else the switch is off, a writing mode, or nothing due
        Rule-->>Screen: false
        Screen->>App: onStart(options)
    end
```
