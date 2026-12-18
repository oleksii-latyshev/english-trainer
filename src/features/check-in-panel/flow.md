# Check-in panel

The small window that opens from Eva in the menu bar. Everything it does is practice the app already
has, shortened: a two-minute talk, today's construction, a minute of self-talk, a native-language sentence to say in English, one due phrase or
mistake, and the current focus rule. Results go through the same commands as the main app, so Memory, the review schedule and
Progress see them. The panel has no streaks and nothing to catch up on.

The panel is a second webview (label `check-in`) that loads `index.html?window=check-in`;
`src/main.tsx` renders `CheckInApp` for it, without the router, the sidebar, the first-run gate or the
auto-navigation of the main window. The webview keeps its state while hidden, so reopening it shows
the same view; the overview and Memory are read again when the window gains focus.

## Home

```mermaid
sequenceDiagram
    actor Learner
    participant Home as PanelHome
    participant Overview as checkInOverviewAtom (core/check-in)
    participant Memory as learningMemoryAtom (core/learning-memory)
    participant View as panelViewAtom

    Home->>Overview: construction, focus rule, snoozed until
    Home->>Memory: due count
    Home-->>Learner: Small talk, A construction, Self-talk (subtitle: the prompt's question while one is open), Due today (only when something is due), Your focus (only when there is a rule)
    Learner->>View: picks a row, the view opens and any capture or speech stops
    Learner->>Home: Open English Trainer or the gear
    Home->>Home: open_in_main_window(none or /settings#check-ins)
    Note over Home: the window gaining focus refreshes the overview and Memory
```

Every kind view ends with three ghost buttons: **Not now** hides the panel, **Snooze 1 h** calls
`snooze_check_ins` (Rust holds nudges for an hour and withdraws a shown one) and hides the panel,
**Open app** shows the main window.

## Small talk and focus talk

```mermaid
sequenceDiagram
    actor Learner
    participant Talk as TalkView
    participant Start as startTalkAtom
    participant Session as core/practice-session
    participant Rust as conversation commands
    participant Turn as sendTurn (core/practice-turn)
    participant Capture as core/answer-capture
    participant Check as finishCheckInAtom

    Learner->>Start: Small talk (or Talk for 2 minutes on Your focus)
    Start->>Rust: get_active_practice_session
    alt a conversation is open already (in the app)
        Rust-->>Talk: session
        Talk-->>Learner: "You're in a conversation in the app", Open app
    else none
        Start->>Session: startPracticeAtom (voice, daily_life, 120 s, steer_to_rule only for the focus)
        Session-->>Talk: opening question spoken and shown
    end
    loop each answer
        Learner->>Capture: mic, then mic again to send
        Capture-->>Talk: transcript
        Talk->>Turn: sendTurn(voice)
        Turn-->>Talk: Eva's reply streams in and is spoken
    end
    Note over Talk: the session clock is checkpointed to Rust (sessionClockAtom), so the minutes count
    Learner->>Talk: Finish
    Talk->>Session: finishPracticeAtom (Rust queues the Debrief)
    Talk->>Check: finish_check_in
    Talk-->>Learner: See the Debrief opens /conversations/<id> in the main window
```

A failed reply keeps the answer and offers Try again. The talk is a normal voice session, so the
Debrief, coaching, speaking minutes, Progress and Eva's growth follow from finishing it. The panel
never starts a conversation while another is open: Rust keeps one open session for the whole app.

## Construction

```mermaid
sequenceDiagram
    actor Learner
    participant View as ConstructionView
    participant Capture as core/answer-capture
    participant Submit as submitConstructionAtom
    participant Rust as try_construction
    participant Check as finish_check_in

    View-->>Learner: Today's construction, Hear it, Means, Use it when, Example with the words marked
    Learner->>View: Hear it
    View->>View: speaks the example with the app's voice
    Learner->>Capture: says a sentence of their own (stops it by hand)
    Capture-->>Submit: transcript, the recording is discarded
    Submit->>Rust: construction id and sentence
    alt the sentence uses it
        Rust-->>Submit: used, saved (the phrase is now in Memory)
        Submit->>Check: finish_check_in
        View-->>Learner: Saved to Memory and the sentence
    else it does not
        Rust-->>Submit: not used
        View-->>Learner: Not quite, try once more with the construction, the mic again
    end
```

## Self-talk

```mermaid
sequenceDiagram
    actor Learner
    participant View as SelfTalkView
    participant Capture as core/answer-capture
    participant Limit as selfTalkLimitAtom
    participant Find as findFixesAtom
    participant Rust as self_talk_check_in
    participant Claude as Claude Code (background provider)
    participant Mistakes as mistakes table and lesson worker

    View-->>Learner: Say it out loud: the overview's self_talk_question (the prompt's question) or "What are you doing right now?"
    Learner->>Capture: mic (stops it by hand)
    Capture-->>View: countdown from 1:00
    opt the minute is up
        Limit->>Capture: stopListening
    end
    Capture-->>Find: transcript, the recording is discarded
    Find->>Rust: transcript
    View-->>Learner: Eva is picking one or two fixes, the panel may close
    Rust->>Claude: transcript as data, native language for the calque source
    Claude-->>Rust: up to two fixes
    Rust->>Rust: keep fixes whose words are in the transcript and that change something
    Rust->>Mistakes: save each as a self_talk mistake, kick the lesson worker
    Rust->>Rust: counts as practice, the nudge interval restarts
    alt fixes
        Rust-->>View: said, better, why, Use/Not contrast, calque source
        View-->>Learner: Fix 1, Fix 2, "Saved to Mistakes for review.", Open Mistakes
    else nothing to fix
        View-->>Learner: Nothing to fix
    else Claude Code failed
        Rust-->>View: IpcError
        View-->>Learner: the message and Try again with the same words
    end
```

The transcript lives only in the panel's memory and the request; Rust stores the fixes, not the
minute of speech.

## Due today

```mermaid
sequenceDiagram
    actor Learner
    participant View as DueView
    participant Runs as ReviewRunService (core/learning-memory)
    participant Capture as core/answer-capture
    participant Rust as memory review commands

    View->>Runs: startItem(first due phrase, else first due mistake)
    Runs->>Rust: start_item_review
    Rust-->>View: one-item run with the cue
    View-->>Learner: "1 of N", the cue as a question
    Learner->>Capture: answers aloud
    Capture-->>View: transcript
    View->>Runs: submit(run, item, transcript)
    Runs->>Rust: submit_memory_recall (the schedule moves exactly as in Memory)
    Rust-->>View: result, saved response, interval
    View->>Runs: finish(run)
    View->>Rust: finish_check_in
    View-->>Learner: You said, Remembered or Not yet, "Next review in N days, same as in Memory."
    alt another item is due
        Learner->>View: Next one (an item answered in this sitting is not asked again)
    else
        Learner->>View: That's enough for now, or Back leaves an unanswered run finished
    end
```

## Say it in English

```mermaid
sequenceDiagram
    actor Learner
    participant View as SayItView
    participant Core as CheckInService (core/check-in)
    participant Rust as say_it commands
    participant Cache as say_it_prompts
    participant Claude as Claude Code (Sonnet, background)
    participant Capture as core/answer-capture
    participant Memory as LearningService

    Learner->>View: Say it in English
    View->>Core: nextSayIt
    Core->>Rust: next_say_it_prompt
    alt a valid sentence is cached
        Rust->>Cache: oldest unanswered, made today in the current native language
        Rust-->>View: id, cue, target, kind (the English stays in Rust)
    else cache empty
        Rust->>Claude: one call for up to 3 targets with About you
        Claude-->>Rust: cue, English, used words per target
        Rust->>Cache: validated sentences
        Rust-->>View: the first one, or none without a native language or targets
    end
    Rust-)Claude: refill to three in the background, one at a time
    View-->>Learner: the cue and "Say it in English with" the target
    alt voice
        Learner->>Capture: mic, then mic again to send
        Capture-->>View: transcript, input spoken
    else typed
        Learner->>View: types it, Check, input typed
    end
    View->>Core: answerSayIt(id, answer, input)
    Core->>Rust: answer_say_it_prompt
    alt the phrase is nowhere in the answer
        Rust-->>Rust: local miss, natural version is the cached English
    else
        Rust->>Claude: target, cue, reference, the answer as data
        Claude-->>Rust: used, keeps meaning, grammatical, natural, why
    end
    opt spoken answer on a phrase
        Rust->>Memory: review_phrase(Remembered or NeedPractice)
    end
    Rust->>Cache: answered, passed, input (the sentence is not stored)
    Rust-->>View: passed, answer, natural, why, counted
    View->>Rust: finish_check_in
    View-->>Learner: Nice or Not quite, You said, Natural, Why on a miss, "Counted as a review in Memory."
    Learner->>View: Another one
```

### From the desktop widget

The widget is one tap on `english-trainer://check-in/say-it`. `open_link` shows the panel and emits
`check-in-say-it` to it. The panel reads a fresh overview, takes the phrase of the hour and opens
Say it with `nextSayIt(phrase)`.

```mermaid
sequenceDiagram
    actor Learner
    participant Widget as EvaWidget
    participant Rust as open_link (Rust)
    participant View as CheckInPanel
    participant Core as CheckInService (core/check-in)
    participant Say as say_it service

    Learner->>Widget: taps the phrase of the hour
    Widget->>Rust: english-trainer://check-in/say-it
    Rust->>View: shows the panel, emits check-in-say-it
    View->>Core: overview
    Core-->>View: phrase_of_hour
    View->>Core: nextSayIt(phrase)
    Core->>Say: next_say_it_prompt(phrase)
    alt a valid cached prompt has that target
        Say-->>View: that prompt
    else today's or a due phrase has that text
        Say-->>View: a prompt written for it
    else a construction or no match
        Say-->>View: the normal next prompt
    end
```

A failed check keeps the sentence waiting and shows the message above the mic, so the learner can
answer again. Nothing is cached without a native language other than English; the view then says
what is missing.

## Your focus

A card with the rule's title and summary and one button, Talk for 2 minutes, which starts the small
talk above with `steer_to_rule`, so Eva steers the conversation toward the rule.

Raw audio is never kept: the capture path discards it after transcription. Nothing from an answer is
written to a log.
