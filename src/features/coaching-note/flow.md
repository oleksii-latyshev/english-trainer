# Coaching note

The review of one answer, and the Debrief of the whole conversation on the wrap-up. Talk never
shows it; Talk only marks an answer (`features/talk-dialogue`). The wrap-up screen
(`screens/wrap-up`) renders `Debrief`, and the write-then-speak review stage renders `AnswerReview`
per answer. `Debrief` takes `renderTake` (the Take button of `features/wrap-up`), `renderShadow` (Shadow it of
`features/shadow-answer`, given the better version and shown next to Hear it) and `isTaken`, so this feature
never imports those.

## Step through the Debrief

One card per spoken answer, in order, with "3 / 8" and Back / Next. A card shows Eva's question,
what was said, the better version with changed words marked, one line of why, the findings grouped
as Fix, Better and Missing word, and the words to take. A behavioural mock-interview answer also shows a STAR line naming the missing parts. Only words in `debrief_words` (at most five
per session, chosen in Rust) get a Take button. After the last card, Finish opens a summary of the
words taken. A taken word the usage review saw the learner use on their own in that answer shows
"✓ Used on your own: <phrase>" under the answer, and the summary lists those words too
(`debrief_wins`, read from Rust; With help never appears). Above them the **Phrase of the week** card (`crutchCardAtom`, `get_crutch_card`; absent while Rust sends `null`) shows the crutch phrase Rust chose, "since 1 Dec", a sparkline of its uses in the last five talks with "6 times today" and "13 → 15 → 12 → 7 → 6 in your last five talks", why it sounds odd, for a calque one muted line naming the native phrase it copies (`useShownCalque`: only when the card's `calque.language` is the native language from `nativeLanguageAtom`), the "Say instead" chips and "In your answer": the learner's own sentence with the phrase marked amber, then the same sentence with the first replacement marked green. With at most one use today a calm line replaces the trend text: "Not once today — 2 more conversations like this and it is done." When this conversation completed the target the card is only the phrase and "Done. You dropped it." The card refetches on the same coaching-update event as the conversation, because the background crutch judge finishes after the Debrief opens. Under it the **Linking word of the week** card (`connectorCardAtom`, `get_connector_card`; absent while Rust sends `null`) shows the word Rust chose (however, instead, which, although, unless, whereas, on the other hand, as a result), "since 8 Dec", "2 times today · aim 2" beside a sparkline of its uses in the last five talks, one line on what it does in a sentence, "Try:" with a short example and "1 of 3 conversations with it at least twice". With no use today the card says "Not yet today. Use it twice next time."; once three conversations in a row used it at least twice it is only the word and "Done. It is part of how you speak now." Then the **Shape of one answer** card (`answerShapeAtom`, `get_answer_shape`; absent while Rust sends `null`) rates the learner's longest answer: one chip per part, "✓ Point", "Reason buried" or "No wrap-up", a one-sentence summary, "You said" with Eva's question and the answer, and "The same answer, reshaped" as four labelled lines (Point, Reason, Example, Wrap-up). Both cards refetch on the same coaching-update event as the crutch card. Below them "Your habits" lists the
plain words Rust counted across recent conversations (`habits`, at most three) as
"very 3.4 → 1.2 per 100 words"; the block is absent while Rust sends none. Last, when the conversation has no open mistake to lock in, "Rule to practise" shows the rule Rust picked
(`focus_rule`: title, one-line summary, "3 times in this conversation · 5 open", a "Came back" chip) with Practise this
rule, which calls `onPractiseRule(rule_key)` from the wrap-up screen; the block is absent when Rust sends none.
With open mistakes the summary opens with the Lock it in offer instead (below) and has no Practise this rule. A pending, paused or failed answer shows the same status line and retry as
`AnswerReview`. A failed answer names its reason (`reason` on the failed coaching state, from Rust):
signed out shows "Claude Code is not signed in" with the `claude auth login` command, a missing CLI
says to install it, a timeout says the check took too long, anything else "Couldn’t check this
answer."; each has Retry. When any answer failed, the summary opens with how many could not be
checked and the most fixable reason (`uncheckedCopy`), so skipping failed answers never ends on an
unexplained empty summary.

## The lesson Debrief

`LessonDebrief` is the Debrief inside Lesson of the day (`screens/wrap-up` › `LessonDebriefScreen`).
It reads `lockInOfferAtom` and shows its first three mistakes (`mainFixes`): Rust ranks them the way
Lock it in picks (§7.1) and sends for each the learner's sentence, the version to keep, the
explanation and a `reason` (`phrase_of_the_week`, `repeated`, `came_back`) shown as a chip. The
status line counts the answers still checking from `conversationAtom`, and empty slots stand in for
fixes not found yet; `uncheckedCopy` names answers that could not be checked. Lock it in (or Next
when nothing is offered or it is done) calls `onNext` at once. All answers switches
`lessonDebriefShowsAllAtom` to the full `Debrief` below, with "← Three fixes" back. The lesson passes
the phrases of the day in as the `phrasesUsed` slot, shown between the fixes and the footer.

```mermaid
sequenceDiagram
    actor Learner
    participant Lesson as LessonDebrief
    participant Offer as lockInOfferAtom
    participant Conversation as conversationAtom
    participant Debrief as Debrief

    Lesson->>Offer: Lock it in offer (reloads on MISTAKES)
    Lesson->>Conversation: coaching states (reloads on coaching updates)
    Lesson-->>Learner: up to three fixes, "Still checking N of M answers", empty slots
    alt All answers
        Learner->>Lesson: All answers
        Lesson->>Debrief: the full Debrief, one answer at a time
        Learner->>Lesson: ← Three fixes
    end
    Learner->>Lesson: Lock it in or Next
    Lesson-->>Learner: onNext, never waiting for coaching
```

## Step through the Debrief: flow

```mermaid
sequenceDiagram
    actor Learner
    participant Debrief as Debrief
    participant Step as debriefStepAtom
    participant Card as DebriefCardView
    participant Take as renderTake slot

    Learner->>Debrief: opens the wrap-up
    Debrief->>Step: step 0
    Debrief->>Card: card 1 of N
    alt ready
        Card->>Service: debriefSelfFix(session, sequence) via selfFixLoadAtom
        alt the answer has an open stored mistake and no answer to it yet
            Card-->>Learner: Fix it yourself: own sentence with the wrong words highlighted, a one-line hint, field with the said fragment, Check, Say it, Show me
            Learner->>Card: Check, Say it then Check what we heard, or Show me
            Card->>Service: answerDebriefSelfFix(session, sequence, answer or null, typed or spoken)
            Service->>Rust: answer_debrief_self_fix, checked locally, the first answer is final
            Rust-->>Card: result, and the ladder moved once on a first-try hit
        end
        opt answered
            Card-->>Learner: outcome on top (note, You wrote and Keep after a typed miss, version to keep, explanation, Use / Not, stronger pass)
        end
        Card-->>Learner: better version, why, findings, words to take
        Card->>Take: each word Rust offered for this answer
    else pending, paused or failed
        Card-->>Learner: "Checking your answer…", or the paused or failed reason with Retry
    end
    Learner->>Debrief: Next
    Debrief->>Step: step + 1
    Learner->>Debrief: Finish on the last card
    Debrief->>Step: step N
    Debrief-->>Learner: summary: answers not checked and why (when any failed), the words taken, "N of M taken"
    Learner->>Debrief: Back
    Debrief->>Step: step - 1
```


### Fix it yourself first

When coaching is ready the card asks `get_debrief_self_fix` (`selfFixLoadAtom`, keyed by the answer
like Say it again). With a stored mistake Rust returns the prompt: the learner's said fragment with
the changed words flagged, the sentence around it, a hint kind with one line, and the fragment to
prefill. Until the learner answers, `SelfFix` replaces the rest of the card (better version,
findings, words to take, Say it again); a failed load or `null` shows the card as before. Check
sends the fix, Say it records through `core/answer-capture` (`selfFixSpeechEffectsAtom` puts the
local transcript into the field, labelled "What we heard — edit if needed", and Check then sends it
as spoken), Show me sends no answer. Rust stores the first answer and
returns the same result on every later call; `selfFixAtom` holds it, and the outcome
(`SelfFixOutcome`) renders above the usual card. The check is local, with no AI call; a correct
first answer moves the mistake one ladder step and `mistakes-updated` refreshes the Mistakes badge.

## Role-play goal

A role-play conversation (`role_play` on the conversation) shows a `GoalCheck` card above every Debrief
step, including the summary: the goal, a chip ("Goal reached", "Not reached yet" or "Checking the goal…")
and one row per goal point. The status and the points come from Rust (`conversation/domain/role_play.rs`),
which adds up the points coaching marked on each answer. While an answer is still being coached the status
is "checking", and the card updates with the conversation. When the goal was not reached, each missed point
lists "Phrases that would have helped". Nothing here is shown during Talk.

## Read the conversation and fill in pending answers

```mermaid
sequenceDiagram
    actor Learner
    participant View as Debrief
    participant Atoms as conversationAtom
    participant Service as CoachingNoteService
    participant Ipc as Ipc and IpcEvents
    participant Rust as get_practice_dialogue

    Learner->>View: opens the wrap-up
    View->>Atoms: useAtomValue and mount the update stream
    Atoms->>Service: readConversation(sessionId)
    Service->>Ipc: get_practice_dialogue
    Ipc->>Rust: invoke (works for a finished session)
    alt turns and coaching
        Rust-->>View: every turn, each answer pending, ready, failed with its reason or paused, and debrief_words
    else IpcError or decode failure
        Rust-->>View: notice with Retry (an earlier read stays visible)
    end
    Note over View: a pending answer shows "Checking your answer…"
    Rust-->>Ipc: coaching-updated for this session
    Ipc-->>Atoms: refresh (no polling), answers fill in where they stand
```

The stream is the same `coaching-updated` signal the wrap-up already listens to; Rust also emits it
when the usage review of the finished session lands (one background call after Finish, covering
answers 1 and 2 and every answer that followed a steered question), so a win fills in without a
reload. The conversation also re-reads on the `MISTAKES` reactivity key, so the rule to practise
appears once the lesson of a mistake from this session is ready. It is read here
too because a retried answer that gave up earlier is not counted as pending, so the wrap-up
summary would not refresh for it.

## A win after the session

```mermaid
sequenceDiagram
    actor Learner
    participant Rust as finish_practice_session
    participant Queue as UsageReviewQueue
    participant Claude as UsageReviewEngine (Claude, Sonnet)
    participant View as Debrief

    Learner->>Rust: Finish
    Rust-->>Learner: wrap-up at once (nothing waits for the review)
    Rust->>Queue: enqueue(session)
    Queue->>Queue: answers 1, 2 and each answer after a phrase or mistake steering question, not yet assessed
    Queue->>Claude: one call with all of them
    alt findings validate
        Claude-->>Queue: findings per answer
        Queue->>Queue: commit each answer atomically (With help never counts)
    else a failure
        Queue->>Queue: retry once after a minute, then give up
    end
    Queue-->>View: coaching-updated, wins fill in
```

Which answer followed which steered target is saved when Eva's steering reply commits
(`turn_steering`), because the steering state of an open session lives in memory only.

Eva also steers one question per session toward the focus rule of an earlier conversation, so the
rule is used in real speech. That steering row has item type `rule`; the usage review treats the
answer after it as an ordinary answer (it assesses phrases, never the rule).

## Check an answer again

```mermaid
sequenceDiagram
    actor Learner
    participant Review as AnswerReview
    participant Retry as retryCoachingAtom
    participant Service as CoachingNoteService
    participant Rust as retry_answer_coaching

    Learner->>Review: Retry (failed) or Try again (paused)
    Review->>Retry: target (session, sequence)
    Retry->>Service: retryCoaching
    Service->>Rust: invoke, which also resumes a paused queue
    alt accepted
        Rust-->>Retry: ok
        Retry->>Review: conversation read again, the answer is pending
    else IpcError
        Rust-->>Review: "Could not ask again. Please retry."
    end
```

## Say it again

Capture is `core/answer-capture` (one microphone path for the whole app). The feature only decides
which answer is being re-spoken (`sayAgainTargetAtom`) and reacts to the transcript.

```mermaid
sequenceDiagram
    actor Learner
    participant UI as SayAgain
    participant Controls as startSayAgain
    participant Capture as core/answer-capture
    participant Effects as sayAgainEffectsAtom
    participant Service as CoachingNoteService
    participant Rust as retry_practice_turn

    Learner->>UI: Say it again
    UI->>Controls: target
    Controls->>Capture: reset, startListening (manual, until stopped)
    Capture-->>UI: requesting, then recording (Stop is enabled once it records)
    Learner->>UI: Stop recording
    Capture->>Capture: transcribe locally
    alt transcript
        Capture-->>Effects: transcript text
        Effects->>Service: compareSecondTry(session, sequence, transcript)
        Service->>Rust: invoke
        alt comparison
            Rust-->>Effects: AttemptComparison (words_to_take, corrections: phrase and said)
            Effects-->>UI: "Second try" with the transcript and two short lists of ✓ said or ✗ not said yet
        else IpcError
            Rust-->>UI: message, capture reset, the learner can record again
        end
    else transcription failed
        Capture-->>UI: message, Retry transcription when the recording was kept
    end
    Learner->>UI: Cancel
    UI->>Controls: cancelSayAgain (drops the target, resets capture, interrupts a comparison)
    Learner->>UI: leaves the card (next answer, another screen)
    UI->>Controls: releaseSayAgain(key) cancels only when this answer is the target
```

The target is the whole better version (`b2_rewrite`), the same text Hear it plays. Rust checks the
local transcript phrase by phrase with `learning::contains_phrase` (`conversation/domain/retry_check.rs`):
each of the card's words to take, and each corrected fragment (a finding's `improved`, an upgrade's
`improved`, a gap word). There is no score. A retry is cued practice: it changes no Memory status or
evidence. Days later `features/say-better` runs the same comparison from Mistakes, drawn with the
same shared `phrase-checks` and `marked-rewrite`.

Only one answer is re-spoken at a time: the other answers' buttons are disabled while one is active,
and every button is disabled while another capture (a Talk answer, a retelling round) holds the
microphone.
`sayAgainActiveAtom` lets the route lock the turn composer while the write-then-speak review stage
is open. A comparison lasts for the life of the screen; Rust also saves it (`attempt_comparisons`).

## Lock it in offer on the summary

`DebriefSummary` reads `lockInOfferAtom(sessionId)` (`get_lock_in`, in `core/mistakes`). When Rust
returns an offer it shows "Now make it stick.", the three-step path, the card "Lock in today's
mistakes" with a preview per chosen mistake, **Lock it in** (**Continue** once started) and **Not
now**, and beside it the cheat sheet per rule (each line with its explanation, the calque note when present and the Use / Not pair) and "Words to remember" with the taken words, their
example and Hear it. **Lock it in** calls `onLockIn(sessionId)` from the wrap-up screen, which opens
`/lock-in/:sessionId`; **Not now** only folds the card for this visit. When the lock-in is done the
card is the done line with **Rehearse phrases**, which calls `onRehearse(sessionId)` and opens
`/rehearse/:sessionId` (`features/phrase-drill`), and the path moves to step 2. While the offer is loading the Rule to practise
block waits; with no offer, or a failed read, the summary is the one described above.

```mermaid
sequenceDiagram
    actor Learner
    participant Summary as DebriefSummary
    participant Offer as lockInOfferAtom
    participant Rust as get_lock_in
    participant Screen as wrap-up screen

    Summary->>Offer: read for the session
    Offer->>Rust: get_lock_in(sessionId)
    alt open mistakes
        Rust-->>Summary: previews, cheat sheet, phase, round, minutes
        Summary-->>Learner: path, card, cheat sheet with explanations and Use / Not pairs, words to remember
        alt Lock it in or Continue
            Learner->>Summary: press
            Summary->>Screen: onLockIn(sessionId)
        else Not now
            Learner->>Summary: press
            Summary-->>Learner: the mistakes stay in the Mistakes queue
        else done
            Learner->>Summary: Rehearse phrases
            Summary->>Screen: onRehearse(sessionId)
        end
    else none
        Rust-->>Summary: null
        Summary-->>Learner: words taken, Rule to practise
    end
    Note over Offer: mistakes-updated refreshes it while coaching lands
```
