# Talk phrases

The phrases of the day pinned in the lesson's conversation, and Eva's hint for one of them. Rust owns the
phrases: `start_practice_session` with `phrases_of_the_day` loads today's phrases into the session, each answer
ticks the phrases it contains (local word match, no AI call), and Eva's prompt lists them with `used`. This
feature only draws what the session holds; `screens/talk` mounts `PhrasePins` above the composer and
`PhraseHint` under the dialogue.

## A phrase ticks

```mermaid
sequenceDiagram
    actor Learner
    participant Composer as talk-composer
    participant Rust as send_practice_turn
    participant State as core/practice-session
    participant Pins as PhrasePins

    Learner->>Composer: answers "We checked, and it turned out that the disk was full."
    Composer->>Rust: transcript
    Rust->>Rust: tick every unused phrase whose form the transcript contains
    Rust->>Rust: Eva's prompt gets the phrases and whether each was used
    Rust-->>State: ConversationTurn with phrases (used flags) and phrase_hint
    State-->>Pins: session.phrases
    Pins-->>Learner: the pin turns green, "Phrases 2 / 3"
```

## Eva's hint

```mermaid
sequenceDiagram
    actor Learner
    participant Gemini
    participant Rust as providers
    participant State as core/practice-session
    participant Hint as PhraseHint

    Rust->>Gemini: instructions with the unused phrases and the [hint: the phrase] line format
    Gemini-->>Rust: reply deltas, then a last line "[hint: push back on]"
    Rust->>Rust: the stream stops at "[", so the hint is never shown in the bubble or spoken
    Rust->>Rust: the hint is kept only when it names a phrase still unused
    Rust-->>State: phrase_hint
    State-->>Hint: session.phraseHint
    Hint-->>Learner: "Good moment for · push back on" under Eva's reply, the pin outlined
    alt the next answer is being replied to
        Hint-->>Learner: hidden until the new reply lands
    else every phrase is used
        Rust->>Rust: no phrases in the prompt, so no hint
    end
```

A failed reply keeps the last pins; nothing here waits for coaching. The pins live in the running app: a
conversation reopened after the app restarts has none.
