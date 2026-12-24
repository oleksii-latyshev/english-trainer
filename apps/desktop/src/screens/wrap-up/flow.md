# Wrap-up screen

`screens/wrap-up` is the focused full page after Finish (the shell hides the sidebar). It composes
`features/wrap-up` (numbers, Take) and `features/shadow-answer` (Shadow it) with `features/coaching-note`
(the Debrief) and passes the first two into the Debrief as slots, because features never import each other.
`app/routes/wrap-up` mounts it, navigates, and starts the Mistakes run behind "Practise this rule"
(`startMistakeRunAtom` with kind `rule`, then dismisses the summary and opens `/mistakes/practice/$runId`),
passing `onPractiseRule` and `isStartingRun` down to the Debrief because features never import each other. It also passes `onLockIn`, which navigates to `/lock-in/$sessionId` (`screens/lock-in`) without dismissing the summary, so Done and Finish later come back to the same Debrief. It also passes `onRehearse`, which navigates to `/rehearse/$sessionId` (`screens/rehearse`); the screen reads `practiceStateAtom` and renders nothing
unless the session is completed.

With a `sessionId` the same screen opens an earlier conversation (`/conversations/$sessionId`): it reads
the summary with `wrapupAtom` (`get_session_wrapup`), titles the page "Your conversation" and shows
one Back button instead of Talk more and Done. Back returns to where the learner came from and the
live summary in `practiceStateAtom` is left alone.

```mermaid
sequenceDiagram
    actor Learner
    participant Route as app/routes/wrap-up
    participant Screen as WrapUpScreen
    participant WrapUp as features/wrap-up
    participant Review as features/coaching-note

    Learner->>Route: Finish on Talk
    Route->>Screen: mounts it with onLeave
    Screen->>WrapUp: useLiveWrapup keeps it current
    Screen-->>Learner: heading, Talk more, Done
    Screen->>WrapUp: WrapUpStats (speaking time, words per minute, average answer)
    Screen->>WrapUp: CheckingNote (Still checking N answers)
    Screen->>Review: Debrief with isTaken, renderTake and renderShadow
    Review-->>Learner: one card per answer, Hear it, Say it again, Shadow it, 3 / 8, Back and Next
    Review->>WrapUp: renderTake gives TakeWord the word Rust offered
    Review->>Screen: renderShadow gives ShadowIt the better version
    Learner->>Screen: Done or Talk more
    Screen->>Screen: dismissSummary
    Screen->>Route: onLeave goes to Start
```

Order: header and actions, three numbers, the "Still checking" line, the Debrief (only when the
session had answers). The Debrief fills in while the learner reads; nothing on this screen blocks
on coaching.

`LessonDebriefScreen` is the same Debrief inside Lesson of the day (`app/routes/lesson/debrief-step`):
no header or numbers, the Claude Code sign-in notice, then `LessonDebrief` from
`features/coaching-note` with `TakeWord` and `useIsTaken` from `features/wrap-up` and `PhrasesUsed`
from `features/lesson-of-the-day` (the lesson view's `phrases`) passed in as slots.
Its `onNext` completes the lesson's Debrief step; see `features/coaching-note/flow.md` › The lesson
Debrief.
