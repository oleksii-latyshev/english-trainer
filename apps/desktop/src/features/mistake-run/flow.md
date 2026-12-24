# Mistake practice run

A run is up to six exercises, one per mistake, planned by Rust (`PracticeService`). The frontend
shows the current exercise, sends answers and follows the results. `runAtom` reads the run and
reloads on the `MISTAKES` reactivity key, so a background result (`mistakes-updated`) fills in
without blocking the run. Which exercise is on screen is `cursorAtom`; without a cursor the run
resumes at the first exercise that has no answer.

## Start and resume

```mermaid
sequenceDiagram
    actor Learner
    participant Lib as Mistakes list or card
    participant Route as MistakesRoute
    participant Start as startMistakeRunAtom
    participant Service as MistakesService
    participant Rust as start_mistake_run

    Learner->>Lib: Practise N, Practise this rule or Practise this
    Lib->>Route: onPractise(target)
    Route->>Start: target, onStarted
    Start->>Service: startRun
    Service->>Rust: kind, id or rule_key
    alt an open run younger than 7 days exists
        Rust-->>Service: the open run, answers intact
    else new run
        Rust-->>Service: up to six exercises
    else nothing due or unreadable
        Rust-->>Start: IpcError, toast with the message
    end
    Start->>Route: onStarted(runId)
    Route-->>Learner: /mistakes/practice/:runId
```

## Typed exercises (Fill the gaps, Fix it)

```mermaid
sequenceDiagram
    actor Learner
    participant Stage as ExerciseStage
    participant Submit as submitAnswerAtom
    participant Service as MistakesService
    participant Run as runAtom

    Learner->>Stage: type the gap words or the rewritten sentence, Submit
    Stage->>Submit: runId, position, answer, typed
    Submit->>Submit: pin the cursor on this exercise
    Submit->>Service: answer_mistake_step
    Submit->>Run: reload
    Run-->>Stage: result with note, version to keep, lesson
    alt pass
        Stage-->>Learner: Right. and Next, or on Fix it the small slip that is left and the version to keep
    else miss
        Stage-->>Learner: Not quite, version to keep, lesson
        opt Fix it and the AI has not looked yet
            Learner->>Stage: Check it
            Stage->>Service: check_mistake_answer
            Service-->>Stage: checking, result arrives with mistakes-updated
        end
        opt first miss
            Learner->>Stage: Try once more
            Stage-->>Learner: inputs again, practice only
        end
    end
    Learner->>Stage: Next
```

## Spoken exercises (Say it, Use it)

Recording, the live transcript and the local transcription are `core/answer-capture`, the same
path as Say it again on the wrap-up. The microphone button is disabled while a Talk conversation is
open or Eva is busy (`micBlockedReason` in the route). `spokenGuardAtom` cancels an unfinished
recording when the run screen closes. `releaseSpoken` drops a recording whose `SpokenAnswer` leaves the screen
(a typed Check moved to the next card) before its transcript is sent, so the next microphone is not
left busy; another answer's live recording shows its reason under the button. While the learner speaks, `SpokenAnswer` shows the live
transcript in the bubble Talk uses (`shared/ui/live-transcript`); `liveTranscriptAtom` keeps the
last text on screen until the answer is checked, so a misheard word is visible before the result.
Esc (`spokenKeyboardAtom`) or Cancel drops the recording before it is sent, and the learner says it
again.

```mermaid
sequenceDiagram
    actor Learner
    participant Stage as SpokenAnswer
    participant Capture as core/answer-capture
    participant Effects as spokenEffectsAtom
    participant Service as MistakesService

    Learner->>Stage: Record answer
    Stage->>Capture: startListening (manual, until stopped: a pause never ends it)
    Capture-->>Stage: live transcript while recording
    opt Esc or Cancel before the answer is sent
        Learner->>Stage: Esc
        Stage->>Capture: reset, nothing is sent
        Learner->>Stage: Record answer again
    end
    Learner->>Stage: Stop recording
    Note over Stage: the live transcript stays until the answer is checked
    Capture-->>Effects: transcript
    Effects->>Service: answer_mistake_step (spoken)
    Effects->>Capture: reset
    alt Say it
        Service-->>Stage: pass or miss at once (local match), a miss marks the spoken words that differ
    else Use it
        Service-->>Stage: checking, Eva checks in the background
        Note over Stage: Next works while it checks
    end
    alt no words heard, unreadable audio or engine failure
        Capture-->>Stage: failed with a record-again or retry recovery, no attempt stored
    end
```

## Checking results and the summary

```mermaid
sequenceDiagram
    participant Rust as background check
    participant Events as mistakesUpdatesAtom
    participant Run as runAtom
    participant UI as ExerciseStage or RunSummary
    actor Learner

    Rust-->>Events: mistakes-updated
    Events->>Run: invalidate MISTAKES, reload
    Run-->>UI: pass or miss replaces checking, no spinner
    alt the check failed (check_failed)
        UI-->>Learner: We could not check this answer, Retry
        Learner->>UI: Retry
        UI->>Rust: retry_mistake_check
    end
    Learner->>UI: Finish or End practice
    UI->>Run: cursor past the last exercise
    Run-->>UI: summary
    UI->>Rust: finish_mistake_run (finishEffectAtom, once)
```

## Lock it in

The same feature runs Lock it in (PRODUCT_SPEC §7.1) for one conversation: five rounds on its main
mistakes (Fix it first), planned and checked in Rust (`get_lock_in`, `start_lock_in`,
`answer_lock_in`, `show_lock_in_answer`). The
screen `screens/lock-in` mounts `LockInRun` for `/lock-in/:sessionId`. Opening it calls
`start_lock_in`, which creates the lock-in or resumes it at the next card, so Finish later and
Continue need no client state. `lockInRunAtom` holds the current view and, after an answer, the
card with its result until Next. The inputs are the ones of the Mistakes run (`ChooseAnswer`,
`GapAnswer`, `FixAnswer`, `SpokenAnswer`) plus `FixItAnswer` for round 0: the learner's own sentence
(`MarkedSentence`, wrong words highlighted), the hint (`HintPill`), the field prefilled with the said
fragment and Check, Say it and Show me. In round 0 Say it puts the local transcript into the field
(`hearAnswer`), labelled "What we heard — edit if needed", and Check sends it as spoken; Fix
yesterday's fix does the same. Say it in round 4 checks what was said and sends the transcript at
once. A lock-in without `has_fix_round` shows four rounds; `SpokenAnswer` hands the local transcript back through
`onTranscript`, so both runs share the recording path of `core/answer-capture`. The offer in the
Debrief (`features/coaching-note`) reads the same data through `lockInOfferAtom`; leaving the run
refreshes it so the Debrief shows Continue or the done line at once.

```mermaid
sequenceDiagram
    actor Learner
    participant Run as LockInRun
    participant Load as lockInLoadAtom
    participant State as lockInRunAtom
    participant Service as MistakesService
    participant Rust as lock-in commands
    participant Offer as lockInOfferAtom

    Learner->>Run: Lock it in or Continue on the Debrief
    Run->>Load: mount
    Load->>Service: startLockIn(sessionId)
    Service->>Rust: start_lock_in
    Rust-->>State: card of the next round, or the summary
    Run-->>Learner: header with the round bar, card
    alt Fix it (round 0)
        Run-->>Learner: own sentence with the wrong part marked and a hint, no answer
        alt Check, or Say it and Check what we heard
            Run->>Service: answerLockIn(lockInId, fix, typed or spoken)
            Service->>Rust: answer_lock_in, checked locally
        else Show me
            Run->>Service: showLockInAnswer(lockInId)
            Service->>Rust: show_lock_in_answer, stored as a miss
        end
    else other rounds
        Learner->>Run: pick, type, write or say the answer
        Run->>Service: answerLockIn(lockInId, answer, input)
        Service->>Rust: answer_lock_in, checked locally
    end
    Rust-->>State: result and the next card
    Run-->>Learner: Right., You fixed it yourself. or Not quite, your typed words marked on a Fix it or Write it miss and your spoken words on a Say it miss, version to keep, Hear it, explanation, calque note when the native language matches, and Use / Not pair
    alt first try missed after Fix it
        Run-->>Learner: comes back once more at the end of the round
    end
    Learner->>Run: Next
    alt a card is left
        Run-->>Learner: next card
    else last answer saved
        Rust-->>Run: summary, ladder steps already moved
        Run-->>Learner: Locked in, dots, Done
    end
    alt Finish later or Done
        Learner->>Run: press
        Run->>Offer: refresh
        Run->>Learner: back to the Debrief
    else Rehearse phrases (end summary)
        Learner->>Run: press
        Run->>Offer: refresh
        Run->>Learner: onRehearse(sessionId), /rehearse/sessionId replaces the page
    end
```

`LockInRun` takes an optional `onDone`. The summary's Done calls it (falling back to `onLeave`), so the
lesson of the day can tell Done (the step is complete) from Finish later (the learner leaves the
lesson). See `features/lesson-of-the-day/flow.md`.

## Fix yesterday

The first step of the lesson of the day (PRODUCT_SPEC §9.6a). `FixYesterdayRun` loads today's set with
`start_fix_yesterday` (Rust `FixYesterdayService`, table `fix_yesterday_items`, one row per item and day) and keeps
the returned view in `fixYesterdayViewAtom`. Each card reuses `FixItAnswer` and `SpokenAnswer`; the outcome shows the
learner's own sentence from the conversation (`prompt.prefill`) with the dropped words struck (`strikeOriginal`), the
typed attempt on a miss, the version to keep with the new words highlighted (`MarkedRewrite`), why and Hear it. The
own sentence stays on the card while saying it aloud and after. Once a card is fixed it asks to say it aloud; what was heard is pinned on screen
(`fixYesterdayPinAtom`) until Next. Next without saying sends `say_fix_yesterday` with no transcript, so a resumed
lesson opens at the first card not yet finished.

Rust reads the fix with `judge_fix` (`mistakes/domain/self_fix.rs`, shared with Lock it in and the Debrief; Mistakes
practice uses the same `read_fix`): fixed, fixed with a small slip, missed, or different from our version (§9.3). A
different answer is stored with `passed` empty and settled by `settle_checks` in the background, with the checker of
Mistakes practice. The check starts after an answer and when the step opens. Its `mistakes-updated` event
invalidates `MISTAKES`; `fixYesterdaySettledAtom` then takes over only the results of cards already answered, so
the card on screen and the pin do not move. The route lives in `features/lesson-of-the-day/flow.md`.

```mermaid
sequenceDiagram
    actor Learner
    participant Run as FixYesterdayRun
    participant Service as MistakesService
    participant Rust as FixYesterdayService

    Run->>Service: startFixYesterday
    Service->>Rust: start_fix_yesterday
    Rust-->>Run: cards with prompt, result, said
    Learner->>Run: Check, Say it or Show me
    Run->>Service: answerFixYesterday(position, answer, input)
    Rust->>Rust: local check, schedule pass or miss, mistakes-updated on a change
    Rust-->>Run: card with the result
    opt different from our version
        Rust->>Rust: settle_checks in the background, the learner goes on
        Rust-->>Run: mistakes-updated, fixYesterdaySettledAtom fills in pass or miss
    end
    Run-->>Learner: the small slip when one is left, own sentence with the dropped words struck, version to keep with the new words highlighted
    Learner->>Run: Say it aloud
    Run->>Service: sayFixYesterday(position, transcript)
    Rust-->>Run: card with what was heard
    Learner->>Run: Next
    alt cards left
        Run-->>Learner: next card
    else
        Run->>Run: onDone
    end
```
