# Lesson of the day flow

One button on Start runs a whole lesson of about 15 minutes in a fixed order, so the learner never
has to choose: Fix yesterday on the learner's own mistakes, a conversation with Eva, its Debrief, Lock it in, a short
retell of the same topic and a one-screen result. Every step can be skipped, and leaving
("Finish later") resumes the same step. Rust owns the steps and their order (context `lesson`, one row
per local day); this feature owns the card, the step strip, the Talk intro, the Lock it in notices
and the result. The route `/lesson` (`src/app/routes/lesson`) composes each step from the existing
screens: features never import each other.

| Step | Shown by | Done when |
| :--- | :--- | :--- |
| Fix yesterday | `FixYesterdayRun` from `features/mistake-run` | Next on the last item, or Next on "Nothing to fix". Not needed when no mistake waits |
| Talk | `TalkIntro`, then the normal `/conversation` | a conversation with answers finishes (see below) |
| Debrief | `LessonDebriefScreen`: the three main fixes of that conversation, live while coaching lands, with All answers | "Lock it in" or "Next" under the fixes, or "Next step" in the frame |
| Lock it in | `LockInScreen`, only once the Debrief offers it | "Done" on its summary, "Next" when nothing is left to lock in, or Rehearse |
| Retell | `RetellDrill` in lesson mode | the retelling is saved; its "Next" opens the result |
| Result | `LessonResult` | "Done" returns to Start |

Skipping Talk makes Debrief and Lock it in not needed: there is no conversation to debrief.

## Start and resume

```mermaid
sequenceDiagram
    actor Learner
    participant Card as LessonCard
    participant Atoms as lessonAtom / startLessonAtom
    participant Rust as lesson (Rust)
    participant Route as LessonRoute

    Card->>Atoms: read today's lesson
    Atoms->>Rust: get_lesson
    Rust-->>Card: none, a lesson in progress, or a finished one
    Card-->>Learner: Start lesson, Continue lesson (step N of 6, Next: step) or See result
    Learner->>Card: Start lesson
    Card->>Rust: start_lesson
    Rust->>Rust: today's lesson, created once; it opens today's Fix yesterday set (mistakes context), and the step is not needed when the set is empty
    Rust-->>Card: the lesson view
    Card->>Route: open /lesson
    Route-->>Learner: the current step under the step strip
    Learner->>Route: Finish later
    Route-->>Learner: Start, where the card reads Continue lesson
```

A lesson belongs to one local day. The card is hidden while a conversation is open, because Start then
shows the conversation to continue.

## Complete or skip a step

```mermaid
sequenceDiagram
    actor Learner
    participant Route as LessonRoute
    participant Atoms as completeLessonStepAtom / skipLessonStepAtom
    participant Rust as lesson (Rust)

    Learner->>Route: finishes a step, or Skip this step
    Route->>Atoms: complete(step, evidence) or skip(step)
    Atoms->>Rust: complete_lesson_step / skip_lesson_step
    alt the step is the current one
        Rust->>Rust: mark it done or skipped, move to the next pending step
    else it was already done
        Rust->>Rust: nothing changes, so a double click is harmless
    else it is another step
        Rust-->>Atoms: invalid_request, a toast
    end
    Rust-->>Atoms: the lesson view
    Atoms->>Atoms: refresh lessonAtom
    Atoms-->>Learner: the next step
```

Talk needs the conversation's session id and Retell needs its session id and last pace; the Rust
domain refuses the step otherwise.

## Fix yesterday

```mermaid
sequenceDiagram
    actor Learner
    participant Route as FixYesterdayStep
    participant Run as FixYesterdayRun (mistake-run)
    participant Rust as mistakes (Rust)

    Route->>Run: micBlockedReason, onDone
    Run->>Rust: start_fix_yesterday
    Rust->>Rust: today's set, chosen once: due, then repeated rules, then the last lesson, at most six
    alt no card
        Run-->>Learner: Nothing to fix from earlier days, Next
    else
        Run-->>Learner: Eva's question, own sentence marked, hint, Check, Say it, Show me
        Learner->>Run: types or says the fix, or Show me
        Run->>Rust: answer_fix_yesterday(position, answer or none, input)
        Rust->>Rust: one try, checked locally, ladder moved like a review
        Rust-->>Run: the version to keep and why
        Learner->>Run: Say it aloud, or Next
        Run->>Rust: say_fix_yesterday(position, transcript or none)
        Learner->>Run: Next after the last card
    end
    Run->>Route: onDone, complete_lesson_step(fix_yesterday)
```

## Talk, Debrief and Lock it in

```mermaid
sequenceDiagram
    actor Learner
    participant Intro as TalkIntro
    participant Talk as core/practice-session
    participant App as useSessionNavigation
    participant Debrief as LessonDebriefScreen
    participant Notice as LockInNotice
    participant Offer as lockInOfferAtom
    participant Run as LockInScreen

    Learner->>Intro: Talk to Eva
    Intro->>Talk: start with the remembered selection, or continue an open conversation
    Talk-->>Learner: /conversation as usual
    Learner->>Talk: finishes the conversation
    Talk-->>App: completed, with the summary
    alt the lesson waits at Talk and the conversation has answers
        App->>Rust: complete_lesson_step(talk, session id)
        App-->>Learner: /lesson at the Debrief, with no separate summary page
    else
        App-->>Learner: /summary as usual
    end
    Debrief->>Offer: the first three mistakes Lock it in would drill
    Debrief-->>Learner: three main fixes, filling in while coaching lands
    opt All answers
        Debrief-->>Learner: the full Debrief, one answer at a time, and back
    end
    Learner->>Debrief: Lock it in or Next, never held back by coaching
    Debrief->>Rust: complete_lesson_step(debrief)
    alt the Debrief still checks answers and offers nothing yet
        Notice-->>Learner: Eva is still reviewing your answers. Lock it in opens when the Debrief is ready.
        Offer-->>Notice: the offer arrives with the mistakes update
        Notice->>Run: opens by itself
    else nothing to lock in
        Notice-->>Learner: a calm line and Next
    else
        Run-->>Learner: the four rounds
        Learner->>Run: Done
        Run->>Rust: complete_lesson_step(lock_in)
    end
```

Any conversation finished while the lesson waits at Talk counts as the lesson's conversation, whether it
was started from the lesson or from Start. The conversation itself never waits for the lesson or for
coaching: the lesson is only called when a step ends.

## Retell and result

```mermaid
sequenceDiagram
    actor Learner
    participant Route as LessonRoute
    participant Drill as RetellDrill (lesson mode)
    participant Rust as lesson / retelling (Rust)
    participant Result as LessonResult

    Route->>Drill: prompt, source line, round seconds, pace line
    Drill-->>Learner: Tell it again, the topic of today's conversation and the pace line
    Learner->>Drill: Begin round 1
    Drill->>Rust: finish_retelling(prompt, one round or three)
    Rust-->>Drill: session id and readings
    Drill->>Route: finished(session id, last pace)
    Route->>Rust: complete_lesson_step(retell, session id, words a minute)
    Drill-->>Learner: the result card, Next
    Learner->>Route: Next
    Route-->>Result: one row per step with Done, Skipped or Nothing due
    Learner->>Result: Done, or Open its Debrief
```

The retell uses the opening question of the lesson's conversation, or a fresh prompt when Talk was
skipped. A pace under the target asks for three short rounds (2:00, 1:30, 1:00); otherwise one round of
2:00. The pace comes from the Progress numbers (`progress` context).

Failures of start, complete and skip show a toast; the learner stays on the same step.
