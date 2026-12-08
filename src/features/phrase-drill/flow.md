# Phrase drill (Rehearse)

Rehearse drills the Debrief's words one phrase at a time in new contexts (PRODUCT_SPEC §7.2).
`DrillRun` opens the drill of one conversation (`/rehearse/:sessionId`) or of the latest one that
still has phrases to drill (`/rehearse`), shows the step the learner is on, and sends each answer to
Rust. Rust owns the content (generated in the background by Claude Code after coaching), the check
of every answer and the order of the steps; the page holds no cursor. It renders `view.next`, the
next step without an attempt, so reopening resumes where the learner stopped. Finish later only
leaves.

Per phrase: **Learn it** (Got it sends an empty answer), **Fill it in** (typed words in a sentence
with a gap), **Say it** (Eva asks a question aloud; the answer is captured locally by
`core/answer-capture`, transcribed on the device, and only the transcript is sent; no raw audio is
kept). A missed Fill or Say comes back once after the last phrase ("Once more at the end"); a
second try is practice only. When `next` is empty the summary lists every phrase with "First try"
or "Second try".

States of the view: `preparing` (Eva says she is preparing the phrases; the page reloads by itself
when the `phrase-drills-updated` event arrives), `failed` (Try again calls `retry_phrase_drill`),
`empty` (nothing to rehearse), `ready`. `DrillCard` is the Start tile; it shows while
`start_phrase_drill(null)` is not `empty`. Answering the last step invalidates `PHRASE_DRILLS`, so
the tile follows.

```mermaid
sequenceDiagram
    actor Learner
    participant Run as DrillRun
    participant Model as model/run (drillRunAtom)
    participant Service as PhraseDrillService
    participant Rust as phrase_drill commands
    participant Worker as drill worker

    Learner->>Run: open Rehearse
    Run->>Model: drillLoadAtom(sessionId)
    Model->>Service: start(sessionId)
    Service->>Rust: start_phrase_drill
    alt preparing
        Rust-->>Run: state preparing
        Worker-->>Service: phrase-drills-updated
        Service-->>Model: invalidate PHRASE_DRILLS, start again
    else failed
        Learner->>Run: Try again
        Run->>Service: retry(sessionId)
        Service->>Rust: retry_phrase_drill
    end
    Rust-->>Run: state ready, items, attempts, next
    loop each step until next is empty
        Run-->>Learner: Learn, Fill or Say for next
        Learner->>Run: Got it, typed words or a spoken answer
        Run->>Service: answer(item, step, tryNumber, answer)
        Service->>Rust: answer_phrase_drill
        alt out of order, empty or too long
            Rust-->>Run: IpcError invalid_request, toast
        else
            Rust-->>Run: passed, diff or words, comes_back, next
            Run-->>Learner: result, then Next
        end
    end
    Run->>Service: start(sessionId) for the final first_try marks
    Run-->>Learner: summary, Done leaves
```
