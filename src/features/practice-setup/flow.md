# Practice setup flow

The choices on the Talk start screen: the **Talk to Eva** button, the one-line summary of the choice,
and **Change**, which opens how to practise, the topic and the suggested length. The selection is a
remembered preference, `practiceSelectionAtom` (`Atom.kvs` over `localStorage`, key
`english_trainer_practice_selection`, decoded with `PracticeSelectionSchema`: each field falls back
to its default when unusable). `TalkStartScreen` reads and sets it; the feature supplies the
controls and the rules that turn a selection into the options Rust receives.

## Choose and start

```mermaid
sequenceDiagram
    actor Learner
    participant Screen as TalkStartScreen
    participant Setup as SelectionLine / ChangePanel / TalkButton
    participant Atom as practiceSelectionAtom
    participant Helper as toPracticeOptions
    participant App as startPractice (app layer)
    participant Rust as start_practice_session

    Screen-->>Learner: "Speak · Work & technology · 10 min" and Change
    Learner->>Setup: Change, then picks how, a topic and a length (5, 10, 15 min or No limit)
    Setup->>Screen: onChange(patch)
    Screen->>Atom: set, kept for the next visit
    Learner->>Setup: Talk to Eva (Chat with Eva, Write to Eva)
    Setup->>Screen: onStart
    Screen->>Helper: selection
    Helper-->>Screen: PracticeOptions (duration_goal_seconds is null for No limit)
    Screen->>App: onStart(options), in the same click that starts the exit animation
    App->>Rust: start_practice_session
    alt cannot start
        Rust-->>App: error text
        App-->>Screen: error
        Screen-->>Learner: StartError with Try again, which starts with the same selection
    else started
        App-->>Learner: opens the conversation
    end
```

## Free topic and Random topic

```mermaid
sequenceDiagram
    actor Learner
    participant Topic as TopicChoice (inside Change)
    participant Helper as canStart / toPracticeOptions
    participant Screen as TalkStartScreen

    Learner->>Topic: chooses Free topic
    Topic-->>Learner: input for the subject, 150 characters at most
    alt subject empty or too long
        Helper-->>Screen: canStart is false, Start is disabled
    else valid
        Helper-->>Screen: topic_custom is the trimmed subject
    end
    Learner->>Screen: Random topic (inside Change)
    Screen->>Helper: toPracticeOptions(selection, "random")
    Helper-->>Screen: topic_id "random", no custom subject
```
