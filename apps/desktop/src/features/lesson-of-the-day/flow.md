# Lesson of the day flow

One button on Start runs a whole lesson in a fixed order, standard (30–45 minutes) or long (about an hour),
so the learner never has to choose more than the length: Fix yesterday on the learner's own mistakes, Phrases of the day, a conversation with Eva, its Debrief,
Lock it in, saying the opening question again and a one-screen result. Every step can be skipped, and leaving
("Finish later") resumes the same step. Rust owns the steps and their order (context `lesson`, one row
per local day); this feature owns the card, the step strip, the Talk intro, the Lock it in notices
and the result. The route `/lesson` (`src/app/routes/lesson`) composes each step from the existing
screens: features never import each other.

| Step | Shown by | Done when |
| :--- | :--- | :--- |
| Fix yesterday | `FixYesterdayRun` from `features/mistake-run` | Next on the last item, or Next on "Nothing to fix". Not needed when no mistake waits |
| Phrases | `PhrasesRun` from `features/phrase-drill` | Next: Talk on its summary, or Next on "No phrases today". Not needed when no phrase can be picked |
| Listen (long only) | `ListenRun` from `features/model-answer`: listen, catch the phrases, shadow | Next after the last sentence; "Next: Talk" skips it when Eva's answer is not ready |
| Talk | `TalkIntro`, then the normal `/conversation` | a conversation with answers finishes (see below) |
| Debrief | `LessonDebriefScreen`: the three main fixes of that conversation, live while coaching lands, with All answers | "Lock it in" or "Next" under the fixes, or "Next step" in the frame |
| Lock it in | `LockInScreen`, only once the Debrief offers it | "Done" on its summary, "Next" when nothing is left to lock in, or Rehearse |
| Say it again | `RetellDrill` in lesson mode (step id `retell`) | the retelling is saved; its "Next" opens the result |
| Write (long only) | `WorkWritingRun` from `features/work-writing` with the phrases of the day | "Next" on its done stage |
| Result | `LessonResult` | "Done" returns to Start |

Skipping Talk makes Debrief and Lock it in not needed: there is no conversation to debrief. A standard
lesson has no Listen or Write: the view leaves them out, so the strip and "step N of M" count only the
lesson's own steps.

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
    Card-->>Learner: Start lesson with Standard or Long (remembered), Continue lesson (step N of M, Next: step) or See result
    Learner->>Card: picks a length, Start lesson
    Card->>Rust: start_lesson(length)
    Rust->>Rust: today's lesson, created once; it opens today's Fix yesterday set (mistakes context) and today's phrases with the due phrases of earlier days (daily_phrases context); each step is not needed when its set is empty
    Rust-->>Card: the lesson view
    Card->>Route: open /lesson
    Route-->>Learner: the current step under the step strip
    opt a long lesson before or at Listen
        Route->>Rust: prepare_model_answer(today's topic), see features/model-answer
    end
    Learner->>Route: Finish later
    Route-->>Learner: Start, where the card reads Continue lesson
```

The length is remembered on this Mac (`lessonLengthAtom`, local storage) and sent with `start_lesson`; an
existing lesson keeps the length it was created with. A lesson belongs to one local day. The card is hidden while a conversation is open, because Start then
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

## Phrases of the day

```mermaid
sequenceDiagram
    actor Learner
    participant Route as PhrasesStep
    participant Run as PhrasesRun (phrase-drill)
    participant Rust as daily_phrases (Rust)
    participant Memory as learning (Rust)

    Route->>Run: micBlockedReason, onDone
    Run->>Rust: start_daily_phrases
    Rust->>Rust: today's set, chosen once from word gaps, calques, the phrase and linking word of the week, upgrades and Debrief words, topped up to three from the work bank, at most five
    Rust->>Memory: save each phrase, first review tomorrow
    alt no phrase
        Run-->>Learner: No phrases today, Next
    else
        loop until next is empty: Meet each, then Build each, then Fill each, then Use each
            Run-->>Learner: the step next points at
            Learner->>Run: Next, ordered words, typed words, a spoken or typed answer, or Show me
            Run->>Rust: answer_daily_phrase(position, stage, answer or none, input)
            Rust->>Rust: checked locally, saved, next step
        end
        Run-->>Learner: summary, Next: Talk
    end
    Run->>Route: onDone, complete_lesson_step(phrases)
```

Later steps read today's phrases with `get_today_phrases` (phrase, forms, meaning, when to use it, an example, source, the answer to its
question and whether it used the phrase).

## Talk, Debrief and Lock it in

The lesson view carries `phrases`: one row per phrase of the day with the learner's sentence that used it in
the conversation (`in_conversation`) and in Say it again (`in_say_again`, once that step is done). Rust reads
the conversation's answers and the retelling text and asks `DailyPhrasesService::used_in`, the one local
check for a used phrase (`daily_phrases` › `phrase_use`): the first sentence with one of the phrase's forms.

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

    Intro->>Rust: get_today_phrases
    Intro-->>Learner: plan: topic, phrases with meaning and example, one-minute countdown
    alt Start now, or the countdown reaches 0:00
        Intro->>Talk: start with the remembered selection and phrases_of_the_day when there are phrases
    else a conversation is already open
        Learner->>Intro: Continue
        Intro->>Talk: continue the open conversation
    end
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
    Debrief-->>Learner: the phrases of the day from the lesson view, each with the sentence that used it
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

## Say it again and result

```mermaid
sequenceDiagram
    actor Learner
    participant Route as LessonRoute
    participant Drill as RetellDrill (lesson mode)
    participant Rust as lesson / retelling (Rust)
    participant Mistakes as mistakes (Rust)
    participant Result as LessonResult

    Route->>Drill: prompt, source line, round seconds, pace line
    Drill-->>Learner: Say it again, the goal line, the topic of today's conversation and the pace line
    Learner->>Drill: Begin round 1
    Drill->>Rust: finish_retelling(prompt, one round or three)
    Rust-->>Drill: session id and readings
    Drill->>Route: finished(session id, last pace)
    Route->>Rust: complete_lesson_step(retell, session id, words a minute)
    Rust->>Rust: heard_again: each Lock it in item against the retelling text
    Rust->>Mistakes: came_back(ids), one ladder miss each
    Rust->>Rust: used_in: each phrase of the day against the conversation and the retelling (daily_phrases)
    Drill-->>Learner: the result card, Next
    Learner->>Route: Next
    Rust->>Mistakes: tomorrow(): Fix yesterday's selection for tomorrow
    Route-->>Result: before and after, Back tomorrow, one row per step
    Learner->>Result: Done, or Open its Debrief
```

The check after the retelling is local and never waits for AI. Rust takes the items of the conversation's
Lock it in (or the ones it would offer) and looks for the changed words of each one, with a neighbour on
each side, in the text of every round: the fix is kept, came back (the old wording again) or was not said.
The result shows the pace of the conversation next to the pace of the retelling and one row per fix. A fix
that came back misses a step once, when the step is first completed, so it is due tomorrow; repeating the
completion changes nothing. "Back tomorrow" lists what Fix yesterday would pick on the next day, read
without creating entries, and marks the fixes that came back today. Each phrase of the day gets a row
from the lesson view's `phrases`: used in the conversation, in Say it again, both or neither, with the
sentence from Say it again. The goal line of Say it again names today's phrases.

The retell uses the opening question of the lesson's conversation, or a fresh prompt when Talk was
skipped. A pace under the target asks for three short rounds (2:00, 1:30, 1:00); otherwise one round of
2:00. The pace comes from the Progress numbers (`progress` context).

Failures of start, complete and skip show a toast; the learner stays on the same step.
