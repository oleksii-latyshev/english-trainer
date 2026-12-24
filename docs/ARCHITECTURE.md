# Architecture

How the running system is shaped. Numbers, limits and error codes live in
[TECHNICAL_REQUIREMENTS.md](TECHNICAL_REQUIREMENTS.md) (TR); behaviour in
[PRODUCT_SPEC.md](PRODUCT_SPEC.md).

## 1. Goals

1. **Low perceived latency:** end of learner speech to first AI audio under 2.5 s (p50).
2. **Conversation never waits for evaluation:** coaching, help and wrap-up run in parallel.
3. **Local first:** speech recognition, history and Learning Memory stay on the Mac.
4. **Replaceable providers:** product logic depends on engine traits, not on a model or CLI.

## 2. Overview

```text
┌──────────────────────── React UI (Tauri WebView) ────────────────────────┐
│ Talk screen · Learning Memory · Settings                                  │
│ Web Audio capture (PCM 16 kHz) · speech playback queue · visuals          │
└───────────────┬──────────────────────────────────────────▲───────────────┘
                │ invoke() (typed)                         │ Channel (streamed chunks)
┌───────────────▼──────────────────────────────────────────┴───────────────┐
│ Rust core                                                                 │
│ conversation/  session orchestration, coaching queue, help, recall        │
│ learning/      normalisation, scheduling, usage and mastery rules         │
│ persistence/   SQLite (single connection behind a mutex)                  │
│ audio/         WAV validation, local Whisper                              │
│ voice/         local natural voice (Supertonic 3 helper)                  │
│ providers/     conversation engines, batch coaching, UsageReviewEngine    │
│ translation/   on-device word and phrase lookup and bundled helper control           │
│ setup/         diagnostics for local dependencies                         │
│ check_in/      menu-bar panel, nudge scheduling, constructions            │
└───────┬───────────────────────────┬──────────────────────────────────────┘
        │                           │
  Local helpers               Conversation / evaluation providers
  whisper.cpp · Supertonic 3  Apple Foundation Models helper · Gemini API · claude
```

## 3. Frontend and Rust split

- React/TypeScript owns UI, audio capture and playback controls. Rust owns sessions, providers,
  persistence, metrics and learning decisions. IPC is typed (TR §10).
- Routes (`apps/desktop/src/app/router.tsx`, in-memory history):

  | Area | Paths |
  | --- | --- |
  | Start and Talk | `/` (Start), `/conversation` (the one Talk screen), `/summary` (wrap-up) |
  | Lesson and follow-ups | `/lesson`, `/lock-in/$sessionId`, `/rehearse`, `/rehearse/$sessionId`, `/retell`, `/write-for-work` |
  | History and progress | `/conversations`, `/conversations/$sessionId`, `/progress`, `/growth` |
  | Mistakes and Memory | `/mistakes`, `/mistakes/$mistakeId`, `/mistakes/practice/$runId`, `/mistakes/say-better`, `/memory`, `/memory/review` |
  | Setup | `/first-run`, `/settings`, `/settings/eva` |

- Frontend layers and state: [engineering/FRONTEND.md](engineering/FRONTEND.md). Backend conventions:
  [engineering/BACKEND.md](engineering/BACKEND.md).
- UI lifecycle states (capture, practice) are discriminated unions.
- Four windows: `main`, the menu-bar panel `check-in` (macOS only), the card `check-in-card` and the
  word panel `word-capture` (both described below). The menu-bar panel loads the same
  bundle as `index.html?window=check-in` and renders its own root without the router or the app
  shell, so it never navigates the main window. Both windows share the Rust state, including the
  single active practice session. The panel opens pages in the main window through
  `open_in_main_window`, which emits `check-in-open-in-app` to it. Closing the main window keeps the
  app (and Eva in the menu bar) running; the window is recreated from the config when needed.
  The panel window is transparent with a native vibrancy effect (Tauri `macos-private-api`,
  `macOSPrivateApi` in `tauri.conf.json`) and is resized to its content height by
  `fit_check_in_panel`, so it never scrolls.
- The opt-in top-right card is a window of its own, `check-in-card` (`index.html?window=check-in-card`),
  with the same transparency and vibrancy. It is created `focusable(false)` and shown with
  `show()` only, so it never takes focus from the app in front; the page asks for the keyboard
  (`take_check_in_card_keyboard`) only when the learner chooses to type. Rust places it top-right
  of the primary display's work area, slides it in and out, and fits its height to the content
  (`fit_check_in_card`).
- The word panel, `word-capture` (`index.html?window=word-capture`), is created by
  `word_capture/` and renders its own root without the router.

### 3.1 Check-ins and nudges

`check_in/` owns the menu-bar item, the panel window and the nudge schedule. A scheduler thread
calls `CheckInService::tick` every 15 seconds. `MacSignals` (`SignalsProbe`) reads what needs no
new permission: seconds since any input and since the last key press (`CGEventSource`), whether
another process records from the microphone (the CoreAudio process list, the default input device
as a fallback), the frontmost app's bundle id (`NSWorkspace`, kept in memory only), whether the
front window fills a display (CoreGraphics window list; no window titles or content are read, so no
Screen Recording permission) and Focus status only where `INFocusStatusCenter` is already
authorized. The pure `Watch` turns successive readings into breakpoints (back after 3 minutes away,
30 seconds after a call releases the microphone, an app switch after 20 minutes in one app, 10
minutes into the day), and the pure `decide_prompt` shows a nudge at an open breakpoint or holds it
with a reason: off, weekend, quiet hours, three skipped in a row, the daily cap, Busy, the gap
(45 minutes doubled per ignored or Busy prompt up to 3 hours), no breakpoint, full screen, Focus,
the microphone or typing. The reason goes to the diagnostics log when it changes, without content.
Focus status is unreliable for an ad-hoc signed app, so nudges are plain `UNUserNotificationCenter` notifications at the active
interruption level, which macOS itself holds back during Focus; time-sensitive is never used. The `Nudger` port is the one
place a prompt is shown: `ChoosingNudger` posts the notification, or, when the `card` setting is on, shows the card window and
emits `check-in-card-offer` with the prompt kind (`construction` or `self_talk`); with the card on macOS is asked for Focus-status
access (`NSFocusStatusUsageDescription`) and not for notifications. The card's outcomes use the same service methods: Later `put_off`, Busy `snooze`,
Answered `practised`, and an untouched minute `ignore` (Ignored). An
unanswered nudge is removed after 20 minutes and counts as ignored. Notifications need the app bundle, so `bun run dev`
(an unbundled binary) shows the menu-bar dot but sends none. Settings, nudge times and today's
prompts (time, kind and outcome: shown, answered, later, busy, ignored; no text, no app) live in
`check-ins.json` in the app data folder, not in SQLite. Check-in results go through the existing
paths: a voice session, `save_phrase` and the spoken-review run. Nudges alternate between the
construction and self-talk (`next_nudge_kind`, the last kind kept in `check-ins.json`). Self-talk
sends the local transcript to the background provider (`run_background_json`, Claude Code), validates
at most two fixes against the transcript in Rust and saves them as `mistakes` rows (category
`self_talk`); the lesson worker is kicked so each gets its lesson like a Debrief mistake.

### 3.2 Desktop widget

The widget is a WidgetKit extension (`EvaWidget.appex`, SwiftUI, small and medium sizes) inside
the app bundle. It never talks to the app: the app writes a JSON snapshot and the widget reads it.
It shows the phrase of the hour; the whole widget is one tap.

```mermaid
sequenceDiagram
    participant Scheduler as check_in scheduler (Rust)
    participant File as widget/snapshot.json
    participant Kit as WidgetKit
    participant Widget as EvaWidget.appex
    Scheduler->>Scheduler: refresh_widget every minute
    Scheduler->>File: write when the hours changed
    Scheduler->>Kit: reloadAllTimelines (Swift static lib)
    Kit->>Widget: getTimeline
    Widget->>File: read (sandbox read-only exception)
    Widget-->>Kit: one entry per hour until 23:00, policy atEnd
    Kit->>Scheduler: english-trainer://check-in/say-it opens the panel on Say it
```

- **Phrase of the hour.** `check_in/phrase_of_hour.rs` picks one phrase per hour from the first
  non-empty pool: today's phrases of the Lesson of the day, then due Memory phrases, then the
  built-in constructions. The index is `(local day × 24 + hour) mod pool size`, so the phrase changes
  every hour and every check-in surface shows the same one for the same hour. The overview carries it
  as `phrase_of_hour`, with the phrase marked inside its example (the phrase or one of its forms,
  ignoring case and curly quotes) and, for today's phrases, the pips (`position` of `of`, at most 4).
- **Snapshot.** `CheckInService::refresh_widget` writes `{ entries }`: one entry per hour from the
  current hour to 23:00, each with its start (`at_ms`) and the phrase fields of that hour (phrase,
  meaning, when, marked example, position, of). It holds phrases only: nothing from transcripts,
  answers or keys. It is written to
  `~/Library/Application Support/com.user.english-trainer/widget/snapshot.json` only when it
  differs from the last one, then `WidgetCenter.reloadAllTimelines()` runs through a Swift static
  library (`apple/WidgetReload.swift`) that `build.rs` links. After the last entry WidgetKit asks for
  a new timeline, so the widget stays current while the app is closed.
- **Look.** The system widget background, so it follows light and dark; text in primary and
  secondary; the accent only on widgetAccentable parts, and the marked phrase is semibold with a
  light fill, so the monochrome desktop rendering still reads.
- **Spike outcome (#282).** Verified on macOS 27 with the Command Line Tools and Xcode 27:
  - an ad-hoc signed appex built with plain `swiftc` (`-application-extension`, entry point
    `_NSExtensionMain`) registers and runs; no Team ID or app group is needed;
  - its sandbox honours `temporary-exception.files.home-relative-path.read-only` for the
    snapshot folder under ad-hoc signing (the probe read the file; `~/Documents` stayed blocked);
  - the Swift static library with an `@_cdecl` entry point links into the Rust binary and reloads
    timelines.
- **Build.** `apps/desktop/scripts/embed-widget.sh` runs after `tauri build` in `apps/desktop/scripts/build-macos.sh`: it
  compiles the extension, puts the appex in `Contents/PlugIns`, signs it with its sandbox
  entitlements and re-signs the app keeping Tauri's entitlements and flags. `bun run dev` has no
  widget. A tap opens `english-trainer://check-in/say-it` (`CFBundleURLTypes` in `Info.plist`), which
  `RunEvent::Opened` turns into the panel under the menu-bar icon plus a `check-in-say-it` event; the
  panel then opens Say it for the phrase of the hour. Windows has no widget and writes no snapshot.

## 4. Audio, speech recognition and speech output

```text
record (AudioWorklet, mono PCM, 16 kHz, browser voice processing off)
  → WAV in memory → invoke(raw bytes) → validate WAV
  → POST to the whisper-server child (model kept loaded) → JSON → transcript
    (fallback: temp dir → whisper-cli → JSON → transcript → delete temp dir)
```

- One warm microphone session stays open while a practice session is active. Warm-up happens once
  at open, not per answer; a short pre-roll keeps the first syllable. Energy-based turn detection
  ends a turn after a pause.
- The `whisper-server` child (Rust `speech_recognition` context) holds the model: one per app run, bound to
  127.0.0.1, started when a session or unfinished Memory review opens or on the first answer,
  restarted once if it dies, stopped on exit (a pid note cleans up after a crash). It is the only
  long-lived process on the speech path; the UI never talks to it. Restart and fallback rules: TR §3.
- Rust builds the initial prompt (question, recent names, glossary).
- While an answer is recorded, a live transcript re-runs the loaded model on the audio so far. It is
  presentation only; only the final transcript is scored. The same ticker serves Talk and the spoken
  Memory review recorders and never opens a second microphone.
- Raw audio exists only in memory and a temporary directory and is deleted after transcription,
  unless the learner opts in to keeping it (TR §8).
- Speech output: the `voice` context owns one persistent Supertonic 3 helper (bundled runtime, downloaded model) behind the
  `SpeechEngine` port, prewarmed outside the conversation queue, returning trimmed PCM WAV over
  typed binary IPC; its process lifecycle stays in Rust. `core/speech` (Effect services, `Stream`,
  `Scope`) turns the reply text stream into audio: it renders phrases ahead of playback, schedules
  them on one Web Audio clock and falls back to macOS system voices for the rest of a stream when
  the engine is busy, slow or unavailable. Interrupting closes the scope. Limits and timings: TR §4.

## 5. Conversation vs evaluation

```mermaid
sequenceDiagram
    actor User
    participant UI
    participant Core as Rust core
    participant STT as Whisper
    participant Conv as ConversationEngine
    participant Eval as FeedbackEngine / help

    User->>UI: speaks
    UI->>Core: WAV
    Core->>STT: transcribe
    STT-->>Core: transcript
    UI->>Core: send turn (transcript, input source)
    par fast path
        Core->>Conv: stream reply
        Conv-->>UI: chunks (Channel)
        UI->>User: speaks first sentence while the rest arrives
    and slow path
        Core->>Eval: rephrasing + focus point, help for next question
        Eval-->>UI: quiet marker in Talk, review on the wrap-up
    end
```

- The reply streams from `send_practice_turn`; the UI queues completed sentences to the speech facade
  independently of coaching.
- Each saved answer joins a per-session coaching queue in Rust. Batches of up to five answers run in
  the background through the Claude CLI; Talk marks the answers and the wrap-up fills in their reviews when
  a batch lands (`coaching-updated` event). The UI re-reads on events and never polls.
- A turn cancellation token is owned by Rust and checked atomically before saving; the UI also
  invalidates late stream and speech callbacks. Voice interruption is opt-in and gated by actual
  echo cancellation.
- Help (answer plan, stuck rescue), session wrap-up and review material are separate background
  calls. None holds the session lock, and none blocks answering.

## 6. Providers

| Engine | Purpose | Adapters |
| :--- | :--- | :--- |
| `ConversationEngine` (tier: conversation) | Short spoken reply + one question | Gemini API (HTTPS streaming, default) raced against the Apple helper as backup; Apple helper (one long-lived process, `prewarm()`); `agy` (legacy: process per turn) |
| Batch coaching (tier: coaching) | Rephrasing and one focus point per answer, up to five answers per call | `claude`, Sonnet (`agy` only if Claude is missing). The Gemini API is not used (its free quota is reserved for conversation) |
| Answer planner | Frame, phrases and hidden example for the current question | Gemini API, question-only prefetch |
| `RescueEngine` | Next step, simpler wording or missing-word candidates during recording | `claude`, Sonnet |
| `ReviewMaterialEngine` | One situation and model sentence per due review item | `claude`, Sonnet |
| Mistake-practice planner | Five questions from recurring mistakes | `claude`, Sonnet |
| `UsageReviewEngine` | Semantic check of phrase use, batched per finished session (frozen subsystem) | `claude`, Sonnet (Gemini API when touched) |
| Word and phrase lookup | Native-language translation + English explanation | Bundled Swift helper `apple-translation`, warm `serve` processes for lookups (macOS Translation + local Foundation Models) |

Rules:

- Call sites choose a **tier**, not a model ID. Every `claude` call names Sonnet
  (`CLAUDE_MODEL`, never optional) and a test checks the command line against a fake CLI.
- Provider output is parsed into typed Rust values; invalid output is a recoverable typed error.
- Only transcript and minimum prompt context leave the Mac. API keys live in an encrypted,
  owner-only file in the app data folder, never in SQLite or logs.
- `claude` (and legacy `agy`) run only in a private temporary directory, never in the repository.
- The word-lookup helper never uses the conversation helper's queue, Gemini or `claude`. Rust owns the
  language preference, validation, concurrency guard and process lifetime. React offers lookup only
  on explicit action within marked English content.

## 7. Learning engine

- Mistakes and phrase cards with review events and a simple interval schedule. Mistake observations
  are stored at once; Memory and due surfaces need two distinct observations.
- Due items enter conversation context on selected turns (at most two targets).
- Spoken recall (daily recall, Memory review) records transcript evidence and updates the schedule
  atomically.
- Input source (`voice`, `edited`, `text`) and cue exposure (help shown) are stored, so cued or typed
  answers never count as independent spoken evidence.
- When a session finishes, one background usage review assesses answers 1 and 2 and every answer
  that followed a steered question against prior targets, with one provider call, and maintains a
  multi-week mastery streak. This subsystem is frozen (TR §9.2).
- Session variants share one session model: topic and time goal with an active-time clock kept in
  Rust, write-then-speak phases, and a five-question mistake-practice plan. Rust validates phase
  transitions. Rehearsal and mistake practice are cued, so they never become independent-use
  evidence. Rules: TR §7.
- Finishing a session makes no AI call: the wrap-up numbers are computed in Rust and the Debrief
  comes from the batch coaching. Review material has its own SQLite cache so background generation
  cannot delay first-answer scoring.
- Answer help calls its providers through the `AnswerPlanner` port of the
  `conversation` context; the session store validates session, sequence and question and caches the
  plan, the Gemini planner and its schema stay in `providers`. Stuck rescue calls the `claude`
  `RescueEngine` through the `RescueProvider` port; the session store validates the question, records
  the help use for the answer and rejects overlapping requests.

## 8. Persistence

SQLite in the app data directory, one connection behind `Arc<Mutex<_>>`, migrations in the
persistence schema module. Provider calls run on blocking worker threads and never hold the lock.
Tables: TR §8. UI-only conveniences (microphone device, flow preferences, Dock icon) live in WebView
storage.

**Notion export.** Off until the learner pastes the token of their own Notion connection. The Rust
`notion_export` context calls `api.notion.com` from its own thread (30 seconds after start, then every
15 minutes, and on Sync now), reads a snapshot without holding the database lock during requests, and
sends only rows whose content changed. Nothing is read back, no AI request is made and no
conversation code calls it or waits for it. Contract: TR §8.1.

## 9. Failure handling

- STT failure: the recording stays in memory for retry until reset; the session is untouched.
- Provider failure or timeout: the answer stays editable and can be resent; nothing is saved for the
  failed turn.
- Coaching, help or wrap-up failure: the conversation continues; failures are visible with retry.
- Missing dependency (Whisper, model, Apple model, API key): Settings shows the status and a
  recovery step; no crash.

## 10. Non-goals for the MVP

Screen or active-app monitoring (beyond the full-screen check in §3.1), cloud speech recognition, a
native Swift rewrite, phoneme-level pronunciation scoring, multi-user features.

