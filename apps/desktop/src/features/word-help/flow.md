# Word help

Type a word in the call with Eva: the learner types a word or phrase in their own language, Eva says
it in English and the same question stays open. It takes no turn and is not coached; the backend
marks the current answer as "used help".
The lookup asks Gemini Flash-Lite first; without a key, a connection or quota it falls back to the
background rescue provider, which can take seconds.

While the field is open the screen locks the turn (`lockTurn`), so Eva stops speaking and the
microphone does not open by itself.

```mermaid
sequenceDiagram
    actor Learner
    participant Button as TypeWordButton
    participant Commands as openWordHelp, askWord
    participant Screen as TalkScreen
    participant Service as WordHelpService
    participant Command as rescue_answer
    participant Speech as core/speech

    Learner->>Button: Type a word
    Button->>Commands: openWordHelp
    Commands->>Speech: stop Eva
    Commands->>Commands: cancel the open recording
    Commands-->>Screen: asking, the turn is locked
    Learner->>Commands: the word, Ask Eva
    Commands->>Service: english(session, sequence, question, word)
    Service->>Command: kind missing_word, the word as the description
    alt candidates
        Command-->>Commands: the first candidate
        Commands-->>Screen: field closed, the turn is free, caption «word» — english
        Commands->>Speech: say the English word, then listen again if hands-free
    else IpcError or no candidate
        Command-->>Commands: typed error
        Commands-->>Learner: the message and Retry, the field stays open
    end
    Note over Commands: Esc or the button closes the field, drops a late reply and listens again if hands-free
```

The caption belongs to the question it was asked on and disappears with the next turn. Recognition
hears only English, so there is no asking aloud.
