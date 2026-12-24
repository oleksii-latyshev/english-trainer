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

## Learn it translation

Learn it shows the phrase's translation into the native language from Translation settings, muted,
right after the phrase and Hear it. The card renders at once; `phraseTranslationAtom` loads the
translation beside it. Rust translates the phrase through the same path as selection translation
(macOS Translation on the Mac; elsewhere the cache, then Gemini, then Claude), with the phrase's
first example as context, and keeps the answer in the `phrase_drills` row with its language. A
later visit reads it from there; a new native language translates again. When translation fails or
is unavailable, nothing is shown and the card works as before. Nothing else on the card is
translated.

```mermaid
sequenceDiagram
    actor Learner
    participant Card as LearnStep
    participant Atom as phraseTranslationAtom
    participant Rust as translate_phrase_drill_item
    participant Store as phrase_drills row
    participant Translation as TranslationService

    Card-->>Learner: phrase, Hear it, meaning, examples
    Card->>Atom: sessionId, item
    Atom->>Rust: translate_phrase_drill_item
    Rust->>Store: cached translation for the native language?
    alt cached
        Store-->>Rust: translation
    else not cached
        Rust->>Translation: phrase, first example as context
        Translation-->>Rust: translation
        Rust->>Store: save with the language
    end
    alt success
        Rust-->>Card: translation, shown muted next to Hear it
    else unavailable or failed
        Rust-->>Card: IpcError, nothing shown
    end
```

## Phrases of the day (lesson step)

`PhrasesRun` is the lesson's second step, between Fix yesterday and Talk. Rust owns the order: every
phrase is met, then every phrase is built, then filled, then used. `DailyPhrasesView.next` names
the step to show and is `null` when the set is finished, so the page keeps no cursor and reopening
the lesson resumes where it stopped. Build's sentence is new to the learner: Claude Code writes it
with the phrase's material (`build_sentence`, its accepted orders in `build_accepted` and one or two
near-miss tiles in `build_distractors`), and built-in phrases carry their own. A phrase whose block
is missing or fails validation builds its shortest Meet example, with no distractors. The only local state is `shownStepAtom`: the step just
answered, kept on screen with its result until Next, because `next` has already moved on. Meet and
Build and Fill answers are typed; Use is spoken or typed. A spoken Use answer lands in the field
("What we heard — edit if needed") so a misheard word can be fixed before Check, and is sent with
`input: spoken`; Type instead and Speak instead switch between the microphone and the field
(`answerModeAtom`, per attempt). A Use
answer that misses the phrase offers Try again while `use_result.done` is false; Next sends no
answer, which closes the phrase. An answer out of order or empty comes back as `invalid_request`
and shows a toast. The summary's "Next: Talk" completes the `phrases` lesson step.

```mermaid
sequenceDiagram
    actor Learner
    participant Route as lesson/phrases-step
    participant Run as PhrasesRun
    participant Service as DailyPhrasesService
    participant Rust as daily_phrases commands

    Route->>Run: mount (mic blocked reason)
    Run->>Service: start()
    Service->>Rust: start_daily_phrases
    Rust-->>Run: earlier, entries, next
    opt earlier phrases due
        Run-->>Learner: Back from earlier first (below)
    end
    alt no entries
        Run-->>Learner: No phrases today, Next completes the step
    end
    loop until next is null
        Run-->>Learner: Meet, Build, Fill or Use for next
        Learner->>Run: Next phrase, tapped words, typed gap, spoken or typed answer, or Show me
        Run->>Service: answer(position, stage, answer or none, input)
        Service->>Rust: answer_daily_phrase
        alt out of order or empty
            Rust-->>Run: IpcError invalid_request, toast
        else
            Rust-->>Run: entries with results, next
            Run-->>Learner: result note kept on screen until Next
        end
        opt Use missed the phrase and tries are left
            Learner->>Run: Try again
        end
    end
    Run-->>Learner: summary, Ready to use or Needs practice
    Learner->>Run: Next: Talk
    Run->>Route: onDone, complete_lesson_step(phrases)
```

### Back from earlier

Before today's phrases, up to three phrases of earlier days come back for a Memory review. On the
first `start_daily_phrases` of the day that comes before any phrase is met, Rust picks the phrase of
the day cards (`phrase_card_origins`, a lesson day before today) that are due and not archived,
oldest review first, and keeps them for the day in `daily_phrase_reviews` with the item they came
from. Nothing due means no rows and no part. Each one shows the item's `build_prompt` (the native
sentence when the translation thread has filled it, otherwise the English meaning; the same thread
translates these items too) under "Say it in English". The learner answers by voice (`SpokenAnswer`,
the same capture and editable "What we heard" field as Use), types, or picks Show me.
`answer_earlier_phrase` checks locally whether the answer holds one of the phrase's forms. Only a
spoken answer writes a Memory review on the card through the usual scheduling: with the phrase it
is Remembered, without it Need practice (back tomorrow). A typed answer or Show me writes nothing, so
the card stays due. The answer is kept once; the English sentence then shows with the phrase marked
and Hear it. `shownEarlierAtom` keeps the answered card on screen until Next. The lesson needs the
Phrases step when either part has something.

```mermaid
sequenceDiagram
    actor Learner
    participant Run as PhrasesRun
    participant Rust as daily_phrases
    participant Memory as LearningService

    Run->>Rust: start_daily_phrases
    opt first open of the day, no phrase met yet
        Rust->>Rust: due phrase of the day cards from earlier days, oldest first, up to three
        Rust->>Rust: keep them in daily_phrase_reviews, translate their prompts in the background
    end
    Rust-->>Run: earlier, entries, next
    loop each earlier phrase without a result
        Run-->>Learner: native sentence or meaning, Say it in English
        Learner->>Run: spoken (edited) or typed answer, or Show me
        Run->>Rust: answer_earlier_phrase(position, answer or none, input)
        alt spoken answer
            Rust->>Memory: review_phrase(card, Remembered or NeedPractice)
        else typed or Show me
            Rust-->>Rust: no review, the card stays due
        end
        Rust-->>Run: result kept for the day
        Run-->>Learner: English sentence with the phrase marked, Next
    end
    Run-->>Learner: today's phrases from Meet
```

### Build prompt in the native language

Each entry carries `build_prompt`: the sentence Build shows above the tiles. When the day's set is
picked (the first `start_daily_phrases` of the day, also reached from lesson planning), Rust stores
every item with the phrase meaning as its prompt (`native_language: null`) and returns at once. A
background thread then translates each `build_sentence` into the native language from Translation
settings through the same path as selection translation (macOS Translation on the Mac; elsewhere
the cache, then Gemini, then Claude) and overwrites the item's prompt with the translation and its
language. Reading or reopening the set never translates. Without a native language, for a sentence
longer than 120 characters, or when a translation fails, the item keeps the meaning; a failure only
reaches the diagnostics log and never blocks the lesson.

```mermaid
sequenceDiagram
    participant Rust as start_daily_phrases
    participant Store as daily_phrase_items
    participant Job as translation thread
    participant Translate as TranslationService

    Rust->>Store: create the day's items, build_prompt = meaning, language null
    Rust-->>Rust: return entries at once
    Rust->>Job: spawn for the day
    Job->>Job: native language from Translation settings
    alt no native language
        Job-->>Store: nothing, items keep the meaning
    else
        loop each item whose prompt is not in that language
            Job->>Translate: build_sentence
            alt translated
                Translate-->>Job: native sentence
                Job->>Store: build_prompt, build_prompt_language
            else failed or unavailable
                Job-->>Job: log, the item keeps the meaning
            end
        end
    end
```

### Build board

`PhraseBuild` shows the native sentence under "Say it in English with" the phrase; with
`native_language: null` it keeps "Tap the words in order. Meaning: …" with the prompt text. The tiles
are `build_words`: Rust shuffles the sentence's words together with `build_distractors`, so a phrase
without a build block gets only the example's words. Because the translation lands in the background
without an event, opening the Build board mounts `buildPromptsAtom`, which reads the set again and
copies only each entry's `build_prompt` into the view; a failed read keeps the meaning. Check sends the
tapped order; Rust passes it when its words equal any of `build_accepted` (case and punctuation do not
matter), which also keeps the phrase in one piece and every distractor out, since accepted versions
are validated that way. A miss marks each placed tile that is out of place in every accepted version
and says what went wrong, in this order: a distractor left in, words still missing, the phrase split,
the order. After Check or Show me the note shows `build_sentence` with the phrase marked, the other
accepted orders, Hear it and one Say it aloud (`DrillCapture`, kept in `spokenBuildAtom`, sent
nowhere: saying it changes nothing); Next moves on with or without it.

```mermaid
sequenceDiagram
    actor Learner
    participant Build as PhraseBuild
    participant Service as DailyPhrasesService
    participant Rust as daily_phrases commands

    Build->>Service: start() on mount (buildPromptsAtom)
    Service->>Rust: start_daily_phrases
    Rust-->>Build: entries, only build_prompt copied into the view
    Build-->>Learner: native sentence or Meaning, shuffled tiles with distractors
    Learner->>Build: tap tiles, Check or Show me
    Build->>Service: answer(position, build, order or none)
    Service->>Rust: answer_daily_phrase
    Rust-->>Build: build.passed = order equals an accepted version
    alt missed
        Build-->>Learner: out-of-place tiles marked, distractor, missing words, split phrase or order
    end
    Build-->>Learner: sentence with the phrase marked, also accepted, Hear it, Say it aloud
    opt say it aloud
        Learner->>Build: speak
        Build-->>Learner: You said, nothing saved
    end
    Learner->>Build: Next
```

## Spoken answer (Use)

`DrillCapture` records through `core/answer-capture`, the same path as Say it in Lock it in. While
the learner speaks it shows the live transcript in the bubble Talk uses (`shared/ui/live-transcript`);
`liveTranscriptAtom` keeps the last text on screen until the field takes it. Esc
(`spokenKeyboardAtom`) or Cancel drops the recording before it is sent. A capture belongs to the
`DrillCapture` that started it: when that control leaves the screen (Type instead, the next phrase)
before a transcript is being checked, `releaseSpoken` drops it, so the next microphone is never left
busy. Another control's live capture shows its reason under a disabled microphone.

```mermaid
sequenceDiagram
    actor Learner
    participant Capture as DrillCapture
    participant Core as core/answer-capture
    participant Effects as spokenEffectsAtom
    participant Run as PhrasesRun

    Learner->>Capture: press the microphone
    Capture->>Core: startListening (manual)
    Core-->>Capture: live transcript while recording
    opt Esc or Cancel before the answer is sent
        Learner->>Capture: Esc
        Capture->>Core: reset, nothing is sent
    end
    opt Type instead or leaving the step before the answer is sent
        Capture->>Core: releaseSpoken, reset, nothing is sent
    end
    Learner->>Capture: press again to stop
    Core-->>Effects: local transcript
    Effects->>Run: onTranscript(transcript), hearUseAnswer fills the field
    Effects->>Core: reset
    Learner->>Run: edit a misheard word if needed, Check
    Run->>Run: answer with input spoken
```
