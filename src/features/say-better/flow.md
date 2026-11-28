# Say it better

A run of up to five earlier answers that have a better version, from sessions before today. The
learner says a better version aloud first, from memory. Only then does the card show the version to
keep, with the changed words marked. Mistakes starts it (`MistakesScreen` composes `SayBetterAction`
beside Practise); the run page is `screens/say-better`.

Rust owns the choice and the schedule (`src-tauri/src/say_better`, `PRODUCT_SPEC.md` §9). The better
version is not sent with a card; it arrives with the result. No AI call is made.

```mermaid
sequenceDiagram
    actor Learner
    participant Action as SayBetterAction
    participant Run as runAtom
    participant Capture as core/answer-capture
    participant Effects as spokenEffectsAtom
    participant Service as SayBetterService
    participant Rust as say_better commands

    Learner->>Action: Say it better (enabled while some answer is due)
    Action->>Run: open /mistakes/say-better
    Run->>Service: start
    Service->>Rust: start_say_better_run
    alt cards
        Rust-->>Run: up to 5 cards: question and what the learner said
    else nothing due
        Rust-->>Run: IpcError, "No earlier answers are waiting right now."
    end
    Learner->>Capture: Record answer, then Stop recording
    Capture->>Capture: transcribe locally
    Capture-->>Effects: transcript
    Effects->>Service: answer(session, sequence, transcript)
    Service->>Rust: answer_say_better_card
    Rust->>Rust: compare_attempts, pass when every word to take and correction was said
    Rust->>Rust: save the review state (due day, interval, passes)
    Rust-->>Effects: better version, the two lists of said or not said, when it comes back
    Effects-->>Learner: "Here is the version to keep" with changes marked, then Next
    Effects->>Service: invalidate SAY_BETTER (sidebar count follows)
    Learner->>Run: Skip (no score) or Next
    Run-->>Learner: after the last card, a summary and Back to Mistakes
```

The comparison is the same one the Debrief's Say it again uses (`compare_attempts`); the lists are
drawn by `shared/ui/phrase-checks` and the marked version by `shared/ui/marked-rewrite`. Capture is
`core/answer-capture` (`captureView`). A run is only held in memory: leaving it keeps every unanswered
card due, and opening Say it better again builds a new run.
