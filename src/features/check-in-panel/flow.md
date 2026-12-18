# Check-in panel

The small window that opens from Eva in the menu bar. Everything it does is practice the app already
has, shortened: a native-language sentence to say in English (opened with the phrase of the hour), a
two-minute talk, a minute of self-talk, one due phrase or mistake, and the current focus rule.
Results go through the same commands as the main app, so Memory, the review schedule and Progress
see them. The panel has no streaks and nothing to catch up on.

The window is a glass popover: transparent, with native macOS vibrancy behind the webview (Rust
`transparent(true)` and a popover `Effect`, which need the `macos-private-api` feature and
`macOSPrivateApi` in `tauri.conf.json`). It never scrolls. `PanelFrame` measures its content with a
`ResizeObserver` and calls `fit_check_in_panel`; Rust sets the window to 340 px by that height and
keeps its top edge under the menu bar. Escape puts the panel off like closing it.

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
    participant Rust as check_in service

    Home->>Overview: phrase of the hour, focus rule, prompt status
    Home->>Memory: due count
    Home-->>Learner: Eva, "Phrase of the hour · HH:00", Settings gear, the phrase in a glass inset, Say it in English
    Home-->>Learner: quiet rows: Due today (only when something is due), Your focus (only when there is a rule), One minute about now (subtitle: the prompt's question while one is open), Small talk
    Learner->>View: Say it in English opens Say it with the phrase of the hour; a row opens its view; any capture or speech stops
    Learner->>Home: the gear
    Home->>Home: open_in_main_window(/settings#check-ins)
    Note over Home: the window gaining focus refreshes the overview and Memory
```

### Footer: what prompts do next

`prompt_status` in the overview comes from Rust, with the same rules and order as the breakpoint
decision (momentary holds such as "too soon", "no breakpoint", typing, full screen and a microphone in
use still read as on). `footerCopy` turns it into one line:

| Status | Line | Control |
| :--- | :--- | :--- |
| on | Prompts on · next one at a break | Busy 1 h (`snooze_check_ins`) |
| busy | Quiet until 16:10 (Busy) | Resume (`resume_check_ins`, clears the snooze) |
| focus | Focus is on, so prompts wait. Everything here still works. | none, a calm notice |
| off | Prompts are off | Settings |
| quiet hours, done for today, weekend | why, and when prompts return | none |

Busy and Resume refresh the overview through the check-in reactivity key, so the footer changes at
once. Views other than Home have no footer: they show the card states with a Back chevron, the kind
label and the timer while recording.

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

    View-->>Learner: One minute about now: the overview's self_talk_question (the prompt's question) or "What are you doing right now?", a timer in the header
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
    View-->>Learner: the cue (17/600, 13 secondary while answering), the target chip, Say it and a Type instead button; the live transcript marks the target; checking keeps the sentence and shows two quiet lines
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
    View-->>Learner: pass: "You used X", You said, More natural; miss: "Almost — one fix", You said, More natural, one why. "Counted as a review in Memory." when it counted
    alt miss
        Learner->>View: Say it again (the same sentence, no new call)
    end
    Learner->>View: Done (a result stays until Done)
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

## Top-right card

With Settings › Check-ins › Show prompts as a card at the top right on, the prompt of a breakpoint is
the card window (`check-in-card`, `index.html?window=check-in-card`, 360 px wide) instead of a
notification. It is a second glass window in the top-right corner of the primary display, 16 px from the
right edge and 8 px under the menu bar. Rust created it `focusable(false)` and shows it with `show()` only, so
the app in front keeps the keyboard; Rust also slides it in and out. `CheckInCard` renders it and reuses the
card states of the panel (`SayItBody`, `SelfTalkBody`, `check-in-card/*`), so the answer, the check
and the result are the same code; only the frame (header with ×, the minute line, the pill) is new.

```mermaid
sequenceDiagram
    actor Learner
    participant Rust as CheckInService::tick and ChoosingNudger
    participant Card as CheckInCard (card window)
    participant Core as CheckInService (core/check-in)
    participant Say as say_it and self-talk models

    Rust->>Rust: breakpoint, card setting on
    Rust->>Card: show without focus, slide in, event check-in-card-offer (construction or self_talk)
    Card->>Core: overview (phrase of the hour for construction)
    Card->>Say: construction: nextSayIt(phrase); self_talk: speaking
    Card-->>Learner: offer: kind (Say it in English, Fix it again for a rule, One minute about now), the cue, the target chip, primary, Type instead
    loop every 100 ms while the offer is untouched
        Card->>Card: the 3 px line drains over 60 s (paused while the pointer is over the card; Rust fits the height)
    end
    alt 60 s untouched
        Card->>Core: ignore (outcome Ignored), dismiss: the card slides out
    else Learner starts
        Learner->>Card: Say it or Talk for a minute (voice), or Type instead
        opt Type instead
            Card->>Core: take_check_in_card_keyboard(true): the card may become key and the field is focused
        end
        Card->>Say: live transcript, then the check (same commands as the panel)
        Say-->>Card: pass or miss; finish_check_in marks the prompt Answered
        Card-->>Learner: the result stays until Done
        Learner->>Card: Done (or Say it again after a miss)
        Card->>Core: dismiss: the card slides out
    else Learner presses ×
        Card->>Card: a recording is cancelled and discarded
        Card-->>Learner: a 48 px pill, "Later — at your next break" (or Busy 1 h behind × on hover or a long press: "Quiet for an hour, until 15:10") and Undo
        alt Undo within 3 s
            Card->>Card: the card is back as it was, nothing was sent
        else 3 s pass
            Card->>Core: put_off (Later) or snooze (Busy), then dismiss
        end
    end
```

An answered or checking card closes with × as Done does: its outcome is already Answered. A card that was
started is never ignored, and a result never closes by itself. The webview keeps its state between
offers; each offer resets the state. The panel and the widget are untouched.

## Your focus

A card with the rule's title and summary and one button, Talk for 2 minutes, which starts the small
talk above with `steer_to_rule`, so Eva steers the conversation toward the rule.

Raw audio is never kept: the capture path discards it after transcription. Nothing from an answer is
written to a log.
