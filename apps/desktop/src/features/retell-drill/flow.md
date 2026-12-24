# Retell 4/3/2 flow

The learner tells one story to Eva three times, in 4, 3 and then 2 minutes. The words are already
found after the first telling, so the shrinking time trains speed and smoothness. The drill has no
conversation: Eva speaks only the prompt and the two round lines, and nothing waits on a provider
or on analysis. Rust owns the prompt candidates, the metrics and the saved session (context `retelling`);
the feature owns the rounds, the countdown and the capture.

| Number | Where it comes from |
| :--- | :--- |
| Words per minute | words of the round transcript over the round's time |
| Long pauses per minute | silences over a second counted from the microphone level (100 ms ticks, level under 0.3 on the capture meter, only when speech follows), because local Whisper returns text and no word timestamps |
| Fillers per 100 words | the plain words `really, basically, actually, just, like, so, very` of the habits list (`learning/habits.rs`), with its rate function |
| Same story | share of round 1's content words (no stopword or plain word, plurals folded) found again in round 3 |

## Run three rounds

```mermaid
sequenceDiagram
    actor Learner
    participant Start as RetellStart
    participant Drill as runDrillAtom
    participant Eva as createPlayback
    participant Capture as answer-capture
    participant Whisper as local transcription
    participant Rust as retelling (Rust)

    Start->>Rust: get_retell_prompt(offset)
    Rust->>Rust: candidates: short answers of the last 14 days, profile, fixed list; minus prompts retold in 7 days
    Rust-->>Start: the prompt at the offset with its source (conversation day, profile or fixed list)
    Start-->>Learner: prompt and "From your conversation on Tuesday" (no source line for the learner's own prompt)
    Learner->>Start: Begin round 1 (Another prompt or a prompt of their own first)
    loop rounds 1, 2, 3
        Drill->>Eva: round line (the prompt and the rule; "Again, in 3 minutes."; "Last time, in 2 minutes.")
        Drill->>Capture: startListening(manual, untilStopped)
        loop every 100 ms until the limit or Finish this round
            Drill->>Capture: read the level, track pauses over 1 s
            Drill-->>Learner: countdown 4:00, 3:00, 2:00
        end
        Drill->>Capture: stopListening
        Capture->>Whisper: transcribe the round
        Whisper-->>Drill: transcript (empty when nothing was heard)
    end
    Drill->>Rust: finish_retelling(prompt, three rounds)
    Rust-->>Drill: session id and four metrics, each with a calm reading
    Drill-->>Learner: result card
```

A microphone or transcription failure ends the drill with a message and a way back to Talk. Leaving
the screen between rounds cancels the capture and the voice; the sidebar stays locked while
recording.

## Retell in the lesson of the day

The lesson of the day (`lesson-of-the-day`) renders this drill with a lesson plan: the prompt is the
topic of today's conversation and cannot be changed, and there is no own prompt. The round limits come
from Rust: three rounds of 2:00, 1:30 and 1:00 when the learner's pace is under their target, otherwise
one round of 2:00. Eva says "Tell it in 2 minutes.", "Again, in 1 minute 30." and "Last time, in 1 minute."
A one-round result has pace, pauses and fillers but no "Same story" reading (nothing to compare), and
the saved session reviews its only round. When the result card appears the drill reports the session id
and the last round's pace to the lesson; the card's "Next" replaces "Done", and "Review round 3" is not
offered because the lesson already has its own Debrief step.

## Review round 3

```mermaid
sequenceDiagram
    actor Learner
    participant Result as RetellResult
    participant Rust as review_retell_round
    participant Queue as CoachingQueue
    participant Route as /conversations/$sessionId

    Learner->>Result: Review round 3
    Result->>Rust: session id
    alt the session is unknown
        Rust-->>Result: invalid_session, a toast
    else
        Rust->>Rust: add round 3 as the one answer of the session (once)
        Rust->>Queue: answer saved, flush
        Result->>Route: open the Debrief of that session
    end
```

The session is of kind `retelling`: it has no answers until this button is pressed, it is left out
of habits and the usage review, and feedback on its one answer does not create Mistakes.
