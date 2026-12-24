# Talk composer

Everything the learner does to give an answer: Eva's stage and status, the microphone control, the
draft, the auto-send countdown, Space and Esc. Recording is `core/answer-capture`, sending and
interrupting is `core/practice-turn`; this feature derives what the learner sees from them
(`TurnState`) and decides what each press means.

## A spoken answer

```mermaid
sequenceDiagram
    actor Learner
    participant Keys as keyboardAtom and MicRow
    participant Commands as commands
    participant Capture as core/answer-capture
    participant Sync as transcriptSyncAtom
    participant Draft as draftAtom
    participant Submit as submitAtom and countdownAtom
    participant Turn as core/practice-turn sendTurn

    Learner->>Keys: press the mic or hold Space
    Keys->>Commands: startAnswer (the countdown stops, Eva is interrupted)
    Commands->>Capture: startListening
    Learner->>Keys: stop, release Space, or pause long enough
    Capture-->>Sync: transcript with a new request id
    Sync->>Draft: text, recognized text, isNewVoice
    alt send voice answers is on, fully hands-free
        Sync->>Submit: send now as voice
    else send voice answers is on
        Sync->>Submit: countdown with a label (editing, Esc or a new press cancels it)
    else off
        Sync-->>Learner: review state, the learner presses Send
    end
    Submit->>Turn: text, source (voice, edited or text), recording length
    alt reply
        Turn-->>Draft: cleared
    else failure
        Turn-->>Learner: the draft stays; the fix is Retry, Switch to Apple on-device or Open Settings
    end
```

An answer the pause ended is sent with `endedByPause`; if the learner keeps talking before Eva's
reply is audible, `core/practice-turn` cancels that reply and the next transcript is sent joined to
the answer it continues (`withContinuation` in `submitAtom`). See `core/practice-turn/flow.md`.

## What the stage shows

`turnStateAtom` orders what the learner can act on above what is merely pending: paused, listening
(manual or auto, live or still opening), transcribing, Eva speaking, thinking, an issue with its
fixes, a transcript to review, idle. The presentation (Eva's mood, title, hint, the short state
word of the folded Eva, the microphone name) comes from `helpers/turn-state`, so the picture, the
status line and the control always agree. Releasing Space before the microphone is live abandons the start, even when the start waits
for a pending reply to be cancelled.

## In the call with Eva

`CallStage` shows Eva large with one status line, `helpers/call-status` wording the same
`TurnState`. `CallAnswer` shows the microphone control only when a press is needed (hands-free off,
or auto-listening not available); in hands-free the call listens by itself.

```mermaid
sequenceDiagram
    participant State as turnStateAtom
    participant Stage as CallStage
    participant Answer as CallAnswer
    actor Learner

    State-->>Stage: paused, listening, speaking, thinking, review, idle
    Stage-->>Learner: Eva and one status line
    State-->>Answer: the same state and the flow settings
    Answer-->>Learner: push-to-talk when needed, the draft to review, notices
```
