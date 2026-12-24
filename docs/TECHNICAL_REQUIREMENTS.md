# Technical Requirements

Contracts the code must keep. Product behaviour: [PRODUCT_SPEC.md](PRODUCT_SPEC.md). Structure:
[ARCHITECTURE.md](ARCHITECTURE.md). Coding conventions: [CODE_REQUIREMENTS.md](../CODE_REQUIREMENTS.md).

## 1. Platform and stack

| Area | Choice |
| :--- | :--- |
| OS | macOS 14+, Apple Silicon. Apple Foundation Models and `apple-translation` need macOS 26+ (Apple Intelligence for the model). |
| Desktop | Tauri v2, Rust stable, SQLite via `rusqlite` (bundled). |
| Frontend | React 19, TypeScript (strict), Vite, Bun, Tailwind CSS v4, Base UI (own kit in `apps/desktop/src/shared/ui`), TanStack Router, Lucide. |
| Quality | Biome, `tsc --noEmit`, `bun test`, rustfmt, Clippy with warnings as errors, `cargo test`; run by Lefthook pre-commit and GitHub Actions CI. |
| Portability | The Rust core compiles and its unit tests pass on Windows (CI job `rust-windows`). Process control, `claude`/`agy` lookup (`.exe`/`.cmd`, `%USERPROFILE%\.localin`, `%APPDATA%
pm`) and the home directory go through `apps/desktop/src-tauri/src/platform`. Off macOS the Apple conversation and translation helpers report "not available on this computer" and Gemini is the conversation provider. Whisper is bundled on Windows (see §3, Windows backend); the natural voice is built there by `apps/desktop/scripts/build-voice-windows.sh` (see §4). |
| Packaging | `bun run build:desktop` → ad-hoc signed `.app` and DMG; the Apple helpers are compiled at build time and bundled. |

## 2. Audio capture

- Web Audio / AudioWorklet: mono, 16-bit PCM, normalised to 16 kHz, WAV in memory. Never rely on
  `MediaRecorder` formats.
- `echoCancellation`, `noiseSuppression`, `autoGainControl` default to `false` (best effort).
  Opt-in voice interruption requests `echoCancellation: { ideal: true }` on the warm practice stream
  only; changing the preference reopens that stream. Voice interruption requires actual
  `track.getSettings().echoCancellation === true` and 300 ms sustained voice onset; otherwise only
  manual interruption. Playback and TTS stop before capture.
- An explicit device uses `deviceId: { exact: id }`; a missing device is a recoverable error, never a
  silent fallback. The device ID is a local WebView preference; the actual label is read from the
  acquired track. Enumerating devices never starts capture.
- **Microphone session:** one open stream, `AudioContext` and worklet. Warm-up once at open (three
  seconds of frames); the session times out after 8 s without readiness and releases the device.
  Frames keep feeding a 300 ms pre-roll ring buffer, a live level and a noise-floor estimate. A
  capture may start before warm-up finished and returns 16 kHz mono WAV plus a signal summary.
- Practice keeps one warm session while a session is active; it is released on finish, unmount,
  device loss or "Pause mic" and reopened when the preferred device changes. Without a session
  (recall drill, Settings test) one is opened, warmed, used and released on the same code path.
- Pre-roll is 300 ms for a manual press, 0 when the assistant was speaking at the press and 0 for
  auto-listening, so the assistant's voice is not captured. Request-to-capture latency is shown as
  "Mic Start".
- **Turn detection** is energy based with an adaptive noise floor. A turn needs about 300 ms of
  speech and ends after the configured pause (default 1.5 s, range 1.0-3.0 s). Auto-listening with no
  speech for 20 s cancels to idle. Esc cancels without sending. "Keep listening" holds the turn open.
  Card exercises that say "then stop" (Say it, Use it, Phrases › Say, Say it again, Fix it aloud,
  Say better, Write for work, shadowing, the retelling) record until the learner stops
  (`untilStopped`): the end pause never cuts them short.
- **Flow preferences** (localStorage): auto-listen (on), hands-free turn end (on), end-of-turn pause
  (1500 ms), auto-send of voice answers (on), edit window before sending (2000 ms, 0-5000 ms).
  Editing the draft stops the countdown; an unedited auto-sent transcript is still `voice`. Auto-listen
  runs only after the AI reply finished speaking, on the Conversation screen.
- **Settings microphone check:** same recorder, stops after 10 s, local playback and discard only,
  shows per-second amplitude, captured vs elapsed duration and reported processing flags. It never
  transcribes, calls a provider or saves audio. Device changes and checks are blocked while practice
  capture is active.

## 3. Speech recognition

- `transcribe_audio` receives raw WAV bytes; Rust validates RIFF/WAVE, mono, 16-bit, 16 kHz, at most
  60 MB.
- Whisper's non-speech annotations (`[BLANK_AUDIO]`, `(music)`) are dropped, and a transcript with
  no letter or digit left (`-`, `...`) is empty: the capture reports no speech and asks to record
  again. Every answer check refuses an answer with no words after normalising, without storing an
  attempt (`has_words`).
- **Model:** `<app data>/models/<model_file>`, chosen in Settings (any plain `ggml-*.bin` name,
  never a path). With no choice stored (`speech_settings.model_file` empty) Rust resolves
  `ggml-small.en.bin` if installed, else `ggml-base.en.bin` (`SpeechSettings::resolved`).
  `ENG_TRAINER_WHISPER_MODEL` overrides the choice and Settings says so. `small.en` is the default
  by measurement (91% of glossary terms recognised vs 74% for base.en; `large-v3-turbo-q5_0` has
  lower word error but 1.15 s vs 0.32 s median per answer).
- **Loaded server (`speech_recognition/infra/whisper_server.rs`):** one `whisper-server` child per app run. Resolved like
  `whisper-cli` (`ENG_TRAINER_WHISPER_SERVER_BIN`, `PATH`, Homebrew paths); started with
  `-m <model> --host 127.0.0.1 --port <free port>` on session open, unfinished spoken Memory review
  open (`warm_speech_engine`, never opens the microphone or blocks recording), model change or first
  transcription. Transcription is multipart `POST /inference` (`file`, `prompt`, `language=en`,
  `response_format=json`) with the blocking `reqwest` client (no proxy). A dead server is restarted
  once; after two deaths with no answer in between, or if it cannot start, it is not started again
  for that model until the model changes or the next session opens, and calls fall back to
  `whisper-cli`. The child is stopped on `RunEvent::Exit` and drop; its pid is noted in
  `<app data>/whisper-server.pid` so a server from a crashed run is stopped first.
  `get_speech_engine_status` feeds Settings ("Kept loaded · ready", "Loading…", "Not running (using
  one-off runs)") and a Whisper server line in setup details.
- **Windows backend:** the Windows bundle carries two whisper.cpp builds under
  `<app folder>\whisper\`: `vulkan\` (built in CI from the pinned release tag `b5907` with `-DGGML_VULKAN=ON`,
  about 20 MB; any GPU with a Vulkan driver) and `cpu\` (the official `whisper-bin-x64.zip`). The tag and commit are
  pinned in `apps/desktop/scripts/whisper-pin.sh`. `apps/desktop/scripts/fetch-whisper-windows.sh` downloads the CPU zip into
  `apps/desktop/src-tauri/resources/whisper-windows`, checking its pinned SHA-256; `apps/desktop/scripts/build-whisper-vulkan-windows.sh`
  clones the tag (commit checked) and builds `whisper-server.exe`, `whisper-cli.exe` and their DLLs with the LunarG
  Vulkan SDK that `apps/desktop/scripts/install-vulkan-sdk-windows.sh` installs from a pinned installer (SHA-256 checked); the
  build output is cached in CI by tag and script hash. The Vulkan SDK is a build tool only: `vulkan-1.dll`
  comes with GPU drivers, is never bundled and is allowed by `apps/desktop/scripts/check-windows-imports.py` as a system DLL.
  Both are run by the Windows installer build; the binaries are not committed, and a `.gitkeep` keeps the folder for `cargo check`. Lookup order (`speech_recognition/infra/binaries.rs`):
  the `ENG_TRAINER_WHISPER_*_BIN` override, then `whisper\vulkan` (skipped when `System32\vulkan-1.dll` is absent),
  then `whisper\cpu`, then `PATH` through
  `platform::find_tool`; macOS keeps `PATH` and Homebrew. The server tries the builds in that order: a Vulkan build
  that exits, does not load the model in time, or logs that it found no Vulkan device is stopped and
  the next one starts. The running backend (`vulkan`/`cpu`, empty for an override or a `PATH` build) is
  `whisper_backend` in setup diagnostics. The model is not bundled: the app downloads it (next bullet).
- **Model download (`speech_recognition/infra/model_download.rs`):** `ggml-small.en.bin` (487,614,201 bytes,
  about 465 MB) is fetched from the whisper.cpp Hugging Face repository at a pinned commit; the URL
  and SHA-256 are constants in `domain/model_download.rs`. Nothing is requested before the learner
  accepts the consent dialog (size and host), shown by Settings › Speech recognition and the first-run
  microphone step whenever `get_speech_model_offer` reports the model as not installed. `download_speech_model`
  (progress channel of `{downloaded_bytes, total_bytes}`, about 200 steps) streams into
  `models/ggml-small.en.bin.partial` on a reader thread, hashes while streaming, and only after the size
  and SHA-256 match renames it over the final name; a mismatch, a stall of 60 s or a write error deletes
  the partial file and fails with a plain message. A `.partial` file is never listed or used as a model.
  `cancel_speech_model_download` stops it within 250 ms and deletes the partial file (error code
  `cancelled`, which the UI treats as a quiet return to the Download button). One download runs at a
  time (`busy` otherwise). After success the engine is warmed, so the server loads the model without an
  app restart. `whisper_model` in setup diagnostics is `missing`, `downloading` or `available`.
  `ENG_TRAINER_WHISPER_MODEL` still overrides the path.
- **Fallback:** `whisper-cli` (`ENG_TRAINER_WHISPER_BIN`, `PATH`, Homebrew paths) in a private temp
  dir, 120 s timeout. Typed `TranscriptionError` codes: `model_missing`, `engine_missing`,
  `engine_failed`, `timeout`, `invalid_audio`, `invalid_output`, `no_speech`, `io_failure`, `busy`.
  A silent recording is `no_speech` on either path and is not retried on the other.
- **Initial prompt (`audio/prompt.rs`):** `<question> Vocabulary: <names from the last three
  answers>, <glossary>.`, at most 500 characters (question cut at a word after 160; session names
  first). Names are words with a capital inside a sentence or inside the word (`CS2`, `TypeScript`)
  not in the glossary. Outside a session it is the glossary alone.
- **Live transcript:** while a Talk or spoken Memory review answer is recorded, the UI calls
  `transcribe_partial` every 1.5 s with a WAV of the audio so far (at most 30 s; capture is not
  interrupted). Rust runs it only if the setting is on, the model is tiny, base or small, and the
  server is ready; it never starts a server, handles one update at a time, gives up after 5 s and
  returns nothing otherwise. Partial audio is not kept. Live text never submits an answer or changes a
  schedule; stop, cancel, skip, end, device loss and unmount dispose updates and late replies cannot
  enter a newer capture. Failures never block the final transcription, which is authoritative.
- **Speech check** (`speech_recognition/domain/speech_check.rs`): 12 fixed sentences read in Settings, stored as `NN.wav`
  (16 kHz mono) and `NN.txt` in `<app data>/speech-check/` (owner-only; "Delete recordings" removes
  the folder and measurements). Measuring runs the app's `whisper-cli` call per chosen model (and
  optionally with `--prompt "Vocabulary: <glossary>."`, at most 500 characters), off the UI thread,
  one at a time. It stores term accuracy (glossary terms as whole words, ignoring case, tolerant of
  spacing and small number words), pooled word error rate on normalised words, median and slowest
  time (whole process) and every transcript, in `speech-check/results.json`. Scoring: `audio/scoring.rs`.
- Recognition uncertainty is never presented as a pronunciation or knowledge error.

## 4. Speech output

- **Natural voice (default):** local Supertonic 3 INT8 in one persistent helper (the small runtime is bundled, the
  model is a download), prewarmed
  outside conversation turns. `prewarm_natural_voice() -> bool` (false while the model is not downloaded);
  `synthesize_natural_voice(text,
  voice_id, speed) -> binary PCM WAV` accepts nonempty text ≤ 4096 bytes, voice IDs 0–9 and a finite
  rate 0.85–1.2. Failures are `IpcError` with `unavailable | busy | invalid_request | timeout |
  process_failed`. WAV frames ≤ 60 s. The inference deadline is 750 ms plus 25 ms per character
  (cap 6 s), after which the helper is killed and recovered. A busy engine never queues. Generated
  audio is never retained or sent anywhere.
- **Natural voice on Windows (x64):** the same helper (`apps/desktop/src-tauri/voice/Speech.cpp`, binary stdin/stdout)
  is compiled with MSVC against the pinned sherpa-onnx v1.13.8 `win-x64-shared-MD-Release` runtime
  (SHA-256 checked, bundles onnxruntime). The script
  `apps/desktop/scripts/build-voice-windows.sh` writes `speech.exe`, the DLLs beside it and `licenses/` (no model) to the
  git-ignored `apps/desktop/src-tauri/resources/natural-voice-windows/`, bundled as `natural-voice/`. CI job
  `voice-windows.yml` (manual, and on changes to the helper or its scripts) builds it, fetches the model into the
  build cache with `apps/desktop/scripts/fetch-voice-model.sh` (never bundled) and synthesises a
  sentence to a WAV with `apps/desktop/scripts/smoke-voice.py --model <folder>`. If `speech.exe` is absent or fails, the engine reports
  `unavailable` and the frontend uses the WebView2 system voice.
- **Natural voice model download (both platforms, `voice/infra/model_download.rs`):** the model is the sherpa-onnx
  `tts-models` release archive `sherpa-onnx-supertonic-3-tts-int8-2026-05-11.tar.bz2` (128,774,318 bytes, about 123 MB;
  URL, size and SHA-256 are constants in `voice/domain/model_source.rs`, mirrored by `apps/desktop/scripts/fetch-voice-model.sh`).
  `get_voice_model_offer() -> { size_bytes, is_installed }`, `download_voice_model(on_progress)` (channel of
  `{downloaded_bytes, total_bytes}`) and `cancel_voice_model_download()` stream the archive into
  `<app data>/voice-models/<name>.tar.bz2.partial`, hashing while streaming. A cancelled or interrupted download keeps
  the partial file and the next start resumes it with an HTTP `Range` request (the kept bytes are hashed again, so
  corruption is caught by the final check); a size or SHA-256 mismatch deletes it. Only after the whole archive matches
  is it unpacked (`tar` and `bzip2`, pure Rust) into `<name>.extracting`: only regular files and folders are allowed,
  every path must sit under the archive's one top folder without `..`, absolute or link entries, and the unpacked size is
  capped. The folder is then renamed to `<app data>/voice-models/<name>`, which is what `is_installed` checks and what
  the helper receives as its model argument. Until it exists the engine answers `prewarm_natural_voice` with `false`
  ("not downloaded", reported as such in setup details), system voices are used, and Settings and setup offer
  "Download Eva's natural voice (~123 MB)". A model that is present but fails to start is "unavailable" with the
  helper's reason and a Retry, never a download offer.
- Each stream freezes voice and rate and plays phrases back to back. Sentences are the unit; a
  sentence is cut only when it is longer than the budget, at a clause boundary (`, ; :` or before
  `and but because so which when`), never leaving a trailing fragment under 16 characters. The first
  phrase of a reply is at most 40 characters so that first audio does not wait for a long
  synthesis. Every later phrase is rendered as soon as it is available, without waiting for the
  current phrase to start, and is sized from the audio already queued (the lead) and the measured
  synthesis speed so that it is ready before the lead runs out (at most 120 characters, up to 24
  more to reach a clause boundary). Rendering pauses while more than 6 s of audio is queued. Rust
  trims model padding in 10 ms RMS windows at 0.003 (−50 dBFS), keeping 40 ms before and 15 ms
  after speech (the model's tail after the last word is a low-level creak, so it is not kept), with
  equal-power fades of 20 ms in and 30 ms out, so a join inside a sentence leaves about 60 ms of silence and no clip ends on a hard
  edge; between sentences the frontend adds a 150 ms pause. Phrases are scheduled on one audio clock (Web Audio) at the output
  device's own rate; `decodeAudioData` converts each 44.1 kHz phrase once, so nothing is resampled
  in real time beside the 48 kHz microphone; a phrase starts exactly where the previous one ends.
- **Fallback:** an unavailable or loading engine uses system speech. A busy engine is retried every
  40 ms inside the guard. A phrase that is not rendered within its guard (800 ms for the first
  phrase; the audio already queued plus 400 ms for later ones), or fails, switches the rest of the
  stream to system speech, which starts after the queued natural audio has ended. One background
  warm-up retries for later turns; if it fails, Settings offers Retry. Late audio after cancel or
  unmount never plays. First audio = media `playing`; completion = final `ended`.
- **System voices** (`speechSynthesis`) stay selectable: non-novelty English voices first, Premium →
  Enhanced → standard, US → UK → other English, stable order; an explicit saved choice wins.
  Adjustable rate; pause, resume, stop, replay. Engine choice and natural voice ID are UI
  preferences, separate from the system voice URI and rate.
- A new recording or AI turn cancels speech.
- Streaming: `beginStream` queues completed English sentences serially, buffering partial words,
  abbreviations, decimals and quotation marks. `finish` adds the unspoken tail once; providers
  without deltas speak the final reply once. Cancel, replacement and unmount invalidate playback
  callbacks. Auto-listening starts only after provider finish and the final speech end, never
  between sentences or after playback failure.
- `cancel_practice_reply(session_id) -> bool` atomically invalidates the pending turn before
  persistence. `ProviderError.code = cancelled` is recoverable; committed turns stay saved. Apple
  cancellation kills/restarts the helper; Gemini cancellation releases the caller promptly and drops
  the stream receiver; legacy CLI calls stay bounded and cancelled results cannot commit.
- Mic/Space, "Speak anyway" while thinking, and Esc interrupt playback and pending generation. Manual
  interruption excludes assistant audio from pre-roll; echo-cancellation-gated voice interruption
  keeps 300 ms. Delayed cancellation cannot restart capture after navigation.
- The timing panel records first text, provider completion, send → utterance start, speech-end →
  utterance start (voice answers) and TTS start. Eva's listening visual follows microphone level;
  speaking follows TTS events. Reduced-motion keeps visuals static.

## 5. Conversation providers

### 5.1 Contract

- `ConversationContext`: `opening_question`; up to 20 `recent_turns` (learner, assistant reply,
  assistant question); `latest_transcript` (1-4,000 characters); at most 1 `learning_targets` item (`MAX_LEARNING_TARGETS`);
  `earlier_answers` (older learner answers, each cut to about 160 characters at a word boundary);
  `asked_questions` (40 most recent, each at most 200 characters; the prompt forbids repeating
  them). One builder serves every turn. Total at most 24,000 characters; over budget, drop condensed
  answers first (oldest first), then oldest turns, then oldest asked questions. Latest transcript,
  opening question and targets are always kept. Each provider compacts its own copy
  (`ConversationContext::compact`): Apple gets the last 6 turns, at most 3,500 characters, 10
  asked questions and no condensed answers; legacy `agy` gets 8 turns and 8,000 characters.
- `ConversationTurn`: `spoken_reply`, `question` (nullable), `provider_latency_ms`, `first_token_ms`,
  `answered_by` (`{ provider: gemini | apple | agy, model, is_backup }`). `agy` returns a
  schema-validated pair (reply ≤ 30 words, question ≤ 20 words; the reply limit depends on style);
  Gemini and Apple return plain text.
- **Settings** (`ai_settings`): provider `gemini | apple | agy` (default `gemini`); `agy_model`
  `default | gemini-3.8-flash-low | gemini-3.8-flash-high`; `eva_style` `short_and_simple | natural`
  (default `natural`; older rows read as `natural`). Model IDs already encode effort; never also pass
  `--effort`.
- **Eva's style** (`ConversationContext.eva_style`, set from saved settings, never serialised into
  model data): `short_and_simple` is one or two short sentences of simple English; `natural` is two
  to four sentences of B2 everyday English with varied reactions, light humour, a short opinion and
  sometimes a deeper follow-up. Both end with exactly one question and give no corrections. Gemini
  `maxOutputTokens` 220, reply cap 520 characters; `agy` `natural` allows 400 characters / 70 words.
- **Streaming:** `send_practice_turn` and `generate_follow_up` take a Tauri `Channel` receiving
  `{ kind: "delta", text }` chunks and still return the final `ConversationTurn`. `agy` sends its
  whole reply as one delta at the end.
- **Plain-text shaping** (`providers/reply_text.rs`, Gemini and Apple): strip markdown, collapse
  whitespace, cap at about 350 characters at a sentence boundary, split off the final sentence ending
  in `?` as `question`. Without one, the whole text is `spoken_reply`, `question` is `null`, and that
  reply is the prompt the learner answers next. Only empty output is an error.
- The answer is saved only after a complete reply; on failure nothing is saved, the session leaves
  `in_flight` and the answer stays editable. Generation runs outside the session mutex. At most one
  in-flight provider request per session; duplicate or stale submissions are rejected.
- **`agy` conversation:** `--print --json-schema --sandbox --disable-slash-commands`, a log file, a
  private temp dir. Two attempts share one 45 s budget. Invalid output returns a typed error with
  `reply_stage` (`envelope`, `schema`, `content`); invalid output is never stored.
- **Apple helper:** one bundled process per app run, started lazily or by
  `prewarm_conversation_provider`; JSON lines (`{id, instructions, prompt}` in; `delta`, `done`,
  `error` out), `streamResponse`. One request at a time, 20 s timeout, restarted once if it died
  before replying. Unavailability maps to typed `unavailable` errors. Apple as the selected provider
  never falls back to another provider.
- **Gemini API:** `streamGenerateContent?alt=sse` over HTTPS (blocking `reqwest` in
  `spawn_blocking`, shared client), 5 s connect / 20 s total timeout, thinking level `minimal`,
  conversation model `gemini-3.5-flash-lite` (tier constant in the adapter). `gemini-3.5-flash` is
  not a fallback (free tier: 20 requests a day). Errors: `unauthorized` (401, 403, 400
  `API_KEY_INVALID`), `rate_limited` (429), `unavailable` (5xx, network), `timeout`, `invalid_output`
  (empty text, blocked prompt).
- **Backup race** (`providers/race.rs`): the Apple model starts when Gemini fails with 429, 5xx or a
  network error, ends with no text, or has produced no text after 2 s. The first stream with text
  wins and the other is dropped; if both fail the Gemini error is reported. Configuration errors
  (`unauthorized`, invalid request) get no backup reply. The origin is stored per turn
  (`turns.answered_by_provider`, `answered_by_model`, `answered_by_backup`; older turns null), returned
  on each `PracticeDialogue` turn and shown under Eva's messages and in "Test AI response".
- **Gemini key:** stored in `<app data>/gemini-api-key.enc` (mode 0600, written via temp file and
  rename): version byte, 12-byte nonce, ChaCha20-Poly1305 ciphertext; key = SHA-256 of a fixed
  context string and the OS machine ID (`machine-uid`). This protects against backups, synced
  folders and copied data folders, not against software running as the user. No OS credential
  prompt. The format, file name and secret derivation are frozen: files written by earlier
  releases must keep decrypting. A file that does not decrypt is `unauthorized` with a request to paste the key again.
  `ENG_TRAINER_GEMINI_API_KEY` overrides it. Read once per run, kept in memory, sent only in the
  `x-goog-api-key` header, never returned to the UI, logged, put in a URL or in an error. Commands:
  `get_gemini_key_status` (`{ configured, source: settings | environment | null }`),
  `save_gemini_api_key`, `delete_gemini_api_key`.
- Call sites choose tiers: `conversation` (fast) and `coaching` (background, batched, `claude`
  Sonnet; the Gemini API is never used for coaching).

## 6. Coaching, help and review providers

All background calls below run through `providers/claude`: `claude -p --model sonnet
--no-session-persistence --tools "" --strict-mcp-config --setting-sources "" --disable-slash-commands
--output-format json --json-schema <schema> -- <prompt>` in a private scratch directory, with the
subscription sign-in (never `--bare`, which skips it). The answer is `structured_output` of the JSON
envelope (`is_error`, `result`, `structured_output`); a missing object is invalid output, "Not logged
in" is `Unauthorized`, quota text is `RateLimited`, a missing binary is `Unavailable`
(`ENG_TRAINER_CLAUDE_BIN`, `PATH`, `~/.local/bin`, `/opt/homebrew/bin`, `/usr/local/bin`). Calls count
against API usage (§10). When Claude Code is not installed but `agy` is, the legacy `agy` adapter
answers instead. Typical latency is 1.5 to 3 s.

### 6.1 Coaching

- **Queue** (`conversation/service/coaching_queue.rs`): derived from SQLite: answers without a
  `turn_feedback` row and with fewer than 2 failed attempts (`coaching_failures`), so a restart
  resumes it. One worker, one batch at a time. A batch of the oldest waiting answers (at most 5)
  starts when 5 wait, on session finish (`flush`), after 60 s of quiet with anything waiting
  (`IDLE_FLUSH`, restarted by every saved answer), or at once for an answer that failed once. A
  failed, empty or invalid batch counts one failed attempt for each answer it missed; an answer with
  2 failed attempts is `failed` with the reason of its last attempt (`coaching_failures.reason`:
  `signed_out` for an expired login, `unavailable` when the CLI is missing, `timeout`, else `other`;
  a missing or unsaved item is `other`) and shows that reason with manual Retry
  (`retry_answer_coaching`, which also resumes a paused queue). Quota never fails an answer; it
  pauses the queue.
- **Quota pause:** Quota text ("usage limit", "hit your limit", 429; legacy agy `RESOURCE_EXHAUSTED`,
  `ProviderErrorCode::RateLimited`) pauses coaching without spending attempts for 30 minutes
  (`QUOTA_PAUSE`, in memory only); then one batch probes, and a limited probe pauses another 30
  minutes. Retry resumes at once. Talking is never blocked.
- Results go through `SessionStore::save_feedback`: the learning engine records one mistake per
  answer (deduplicated by normalised key); typed or edited answers keep their evidence rules. Saving
  works after the session finished. After each batch Rust emits `coaching-updated { session_id }`.
- **Batch call** (`providers/claude/coaching.rs`, prompt and validation shared with
  `providers/agy/coaching.rs`): one `claude` call on Sonnet, 170 s process budget. Batches of 5 were
  chosen by measurement on the legacy provider (one answer per call exhausted its quota after about
  54 calls). The prompt ("do not use any tools or
  commands") gets `{ n: sequence, question, transcript }` per answer. The level is B1 to B2:
  natural spoken English usable tomorrow at work, not native polish, no rare or literary words.
  Fillers and roundabout phrasing are signals for gaps; likely speech-recognition errors are still
  ignored. The schema returns
  `answers[{ n, mistakes[0..2]{ original, improved, explanation, category }, upgrades[0..2]{ original,
  improved, explanation }, gaps[0..2]{ original, word, meaning }, words_to_take[0..2]{ phrase,
  meaning, example }, rewrite }]`, read from `structured_output`. `rewrite` is the whole answer one
  step above the learner's level. An upgrade must teach a word, collocation or phrase the learner
  did not use; a tense or agreement fix is a mistake. Each answer is validated alone, and every
  list drops its invalid entries instead of failing the answer: texts are plain single lines within
  bounds (fragments 180, explanation, meaning and example 240 characters, rewrite at most twice the
  answer, 600 to 4,000), `original` of a mistake, upgrade and gap must occur in the transcript, an
  upgrade or mistake differs from its `improved`, a gap word is not already in its `original`, and a
  word to take must occur in the better version (`rewrite`, a mistake or an upgrade) with an
  example that contains it. Entries are deduplicated by normalised text. Lists are capped at two.
  A bad rewrite costs only its own answer.
- `TurnFeedback` (ts-rs, stored as JSON in `turn_feedback.feedback_json`) is
  `{ focus_feedback[0..2], b2_rewrite, upgrades, gaps, words_to_take }`. The new lists are
  `#[serde(default)]`, so rows saved before them read as empty lists and need no SQL migration.
  The Mistakes flow records only `focus_feedback[0]`, as before.
- **Habits** (`learning/habits.rs`, `persistence/habits.rs`; local, no AI, never on the turn path):
  `finished_session_texts` joins the learner's saved answers (voice, edited and typed first
  answers of finished conversation sessions up to the one shown; mistake practice and retries are
  not counted) into one text per session, newest 30 sessions. `top_habits` normalises each text
  with `normalize_phrase` (case, punctuation, curly apostrophes), ignores sessions under 50 words
  and reads the last 5. It counts, per 100 words, a fixed list (very, really, thing/things, stuff,
  good, bad, big, nice, a lot / lots of, get/got, do/did/does, make/made, like, basically, actually,
  just, so) and any other word of three or more letters outside a small stopword list whose rate
  over those sessions is at least 2. A habit is said in at least 2 of the sessions and has a mean
  rate of at least 2 (listed words: at least 1); the top 3 by mean rate are kept. `Habit { word,
  from_rate, to_rate }` is the rate in the earliest and the latest session read, rounded to one
  decimal. Fewer than 2 qualifying sessions give no habits. `PracticeDialogue.habits` carries them;
  `CoachingAnswer.habits` gives the words to the coaching prompt as data, and the prompt tells the
  model to prefer findings that replace them.
- **Words to take cap** (`conversation/domain/debrief.rs`): `PracticeDialogue.debrief_words` lists
  at most five `{ sequence, phrase, meaning, example }` across the session's ready answers: first
  words whose gap or upgrade `original` contains a habit word, then of gaps, then of upgrades, then of vocabulary mistakes, then the remaining
  `words_to_take`, each group in answer order, deduplicated case-insensitively. A word not in the
  list cannot be taken from the Debrief. Taking calls `save_phrase_card` with the session and answer.
- **Steering** (`conversation/service/turn.rs`, `persistence/learning_targets.rs`): `begin_turn`
  attaches one learning target when the number of earlier answers is a multiple of three (the reply
  to answers 1, 4, 7 …) and the session is not mistake practice. `next_learning_target` returns the
  oldest due taken phrase from an earlier session, else the oldest due mistake with two sightings
  from an earlier session, skipping the keys kept in `ActiveSession.steered_targets` (in memory; a
  key is added when the reply succeeds). It adds no provider call, only the context.
  A third kind, `rule` (`SteeringKind::Rule`, not a `LearningItemType`), is the focus rule of the
  most recent of the last five earlier sessions that had one (`session_rule_counts` +
  `pick_focus_rule`, as in the Debrief) whose rule still has open mistakes. It is preferred from the
  second steering turn on (answer 4 and later, when `turns.len() >= 3`), is used at most once per
  session, and fills in on answer 1 only when no phrase or mistake is due. The target is
  `{ kind: "rule", cue: rule title, target: card summary }` and its key id is the latest open
  mistake of that rule. The prompt asks for a question whose natural answer needs the rule and
  forbids naming it or mentioning grammar. It is one more local SQL read on the same path.
- **Wins** (`persistence/usage_wins.rs`): `PracticeDialogue.debrief_wins` lists
  `{ sequence, phrase }` for `learning_usage_events` of type phrase with outcome `correct` in the
  session, joined to `phrase_cards`. With help, incorrect and uncertain events are never listed.
  The session usage review (§9.2) emits `coaching-updated` after each run so the wrap-up re-reads.
- `get_practice_dialogue` returns `debrief_words[]` (the capped words above), `debrief_wins[]`, `habits[]`, `focus_rule` and `coaching[]` per turn: `{ state: pending | paused | failed }` or
  `{ state: ready, feedback }`. It reads an open session from memory and a finished one from SQLite
  (opening question and turns), so the wrap-up shows the whole conversation. Talk uses only the
  state (marker: pending → faint dot, ready → "N tip(s)" or "Looks good", failed or paused → none);
  the wrap-up renders the feedback (`features/coaching-note`, re-read on `coaching-updated`). `get_session_wrapup(session_id)` rebuilds a finished session's
  wrap-up; `FinishedPracticeSession` has `pending_coaching` and `is_coaching_paused`.
  `focus_rule` is `null` or `{ rule_key, title, summary, in_session, open, came_back }`: the rule with
  the most mistakes recorded in the session (`mistake_occurrences` joined to `mistakes.rule_key`, so
  mistakes whose lesson is not ready are skipped), ties broken by the open mistakes of that rule.
  `other` is never chosen and `word_choice` or `collocation` only when no grammar rule was broken.
  Title and summary come from `RuleKey::info()`; `open` counts unarchived, unfixed mistakes of the
  rule; `came_back` means the rule has occurrences in an earlier session. Selection is
  `learning/focus_rule.rs`, the read is `persistence/focus_rule.rs`.
  `retry_practice_turn` saves a second attempt against the whole better version and returns a local
  `AttemptComparison` (`words_to_take` and `corrections`, each `{ phrase, said }`); it works for
  an open session (rejected with `busy` while a reply is in flight) and for a finished one
  (rejected with `invalid_session` when the session does not exist)
  (practice only: it never changes Memory).

### 6.2 Session wrap-up (F9)

- Finishing a session makes no AI call and writes no wrap-up row. `get_session_wrapup` computes the
  numbers (speaking time, words per minute, average answer, each against earlier sessions) and
  `pending_coaching` from SQLite. The legacy `session_wrapups` table is no longer read or written; it
  stays in the schema because migrations are additive.
- The wrap-up lists no phrases to save; the Debrief (§6.1) takes words with `save_phrase_card`.

### 6.3 Answer help (F6)

- `prefetch_answer_plan(session_id, sequence, question, retry?)` (snake-case arguments) returns
  `{ frame[3], phrases[3..5], model_answer, adaptation }` for the active unanswered spoken question.
  Gemini receives only that question, uses JSON-schema output and the usage tracker. Every field is
  validated: plain English, bounded, at most 60 words per field, complete model answer, bracketed
  adaptation slots. Response bounded to 16 KB; invalid output is a recoverable typed error.
- One in-memory question cache (including failures) behind its own mutex. Concurrent prefetches
  coalesce; a failed plan is regenerated only on explicit Retry. Session, phase, sequence and exact
  question are checked before and after preparation. No session lock during generation.
- Prefetch writes no help exposure. Opening Frame, Phrases or Example first awaits the per-answer cue
  write; if it fails, help stays hidden with a recovery notice. The cue persists in SQLite and
  makes that answer's correct uses count as "with help" in the spoken usage review (§9.2).
- H opens Frame; 1/2/3 select Frame/Phrases/Example. Example supports Play and Hide and closes on
  capture. The optional Frame timer uses a 15 or 30 s deadline, cancels on capture, closure or
  question change, suppresses auto-listening without releasing the microphone and never starts
  capture. Missing keys, quotas and invalid plans leave answering usable.

### 6.4 Stuck rescue (F7)

- `transcribe_rescue` receives a raw WAV snapshot (React copies the newest 15 s) and positive
  `x-session-id` / `x-answer-sequence` headers. Rust validates the active unanswered spoken question
  before and after local STT. The loaded server has a 3 s attempt bound including waiting for a live
  update; no server restart, final-transcription fallback, audio retention or live-setting change.
  Busy, unready and no-speech states offer recovery while recording continues.
- `rescue_answer(session_id, sequence, request)` (snake-case) with request
  `{ kind: next_step | simpler | missing_word, question, partial_transcript, description }`, bounds
  500 / 1500 / 300 characters. Next step and simpler use a fresh snapshot; missing word uses the
  English description alone and works without recognised speech. Rust validates session, phase,
  sequence and exact question, saves the per-answer cue before the provider call and revalidates
  after. A separate concurrency guard never holds the session mutex across generation.
- `RescueEngine`: one `claude` call on Sonnet, 20 s process bound, no automatic retry. Response is either one plain English suggestion (at most 160 characters / 30
  words) or 3-5 distinct terms of 1-3 words. Unknown fields, wrong variants, translations and markup
  are typed errors. The 20 s bound does not guarantee the under-10-second target; latency is checked
  live, separately from deterministic tests.
- Stuck / S works only during a spoken recording; it ignores text fields, focused controls, IME,
  repeats and modifiers. An open panel suspends hands-free end-of-turn and auto-listen idle expiry;
  dismissal and failure release only its own hold. Stop and Cancel stay usable. Selecting a word
  neither edits nor sends the answer. Late results are discarded by recording identity and question
  scope. Help never plays TTS over the microphone. Cued answers never count as independent
  evidence; the usage review records their correct uses as "with help".

## 7. Sessions and input provenance

- One Talk mode with a suggested 5, 10 or 15 minute goal (default 10) or no goal at all.
  Reaching a goal never finishes the session or blocks answers. The eight-answer field remains only for the daily-recall gate. New
  sessions are stored with mode `conversation`; sessions saved as `coach` by older versions read the
  same way. The database mode stays internal; practice modes (§7.1) cross IPC separately.
- `get_practice_dialogue(session_id)` returns `{ session_id, opening_question, turns, input_sources,
  reply_times_ms, answer_durations_ms, help_used, coaching }` for the active session. The three lists
  after `input_sources` align with `turns`: time to Eva's first words (falls back to total provider
  latency; `null` for older turns), spoken answer length (`null` for typed or older answers), and
  whether help was opened. Stored in `turns.reply_ms`, `turns.answer_duration_ms` and
  `answer_help_uses(session_id, sequence)`.
- `send_practice_turn` takes optional `answer_duration_ms` (voice and edited only) and optional
  `input_source` (`voice | edited | text`; omitted means `text`), saved atomically with the answer in
  `turn_input_sources`. Failed provider calls save nothing. Optional `continues_turn` (the answer's
  sequence) joins speech that continued an answer sent too early: when the latest saved turn is
  that sequence, a voice turn whose transcript the new text starts with, it is deleted (its
  feedback with it) and the joined text is saved as the same turn; when nothing was saved for it
  (the reply was cancelled first) the joined text is a plain new turn; any other sequence is
  rejected.
- `record_answer_help_used(session_id, sequence)` is idempotent, rejects other sessions and any
  sequence but the pending answer, and changes no learning or mastery rule.
- Voice auto-send applies only to a new successful transcription and only when enabled. Drafts stay in
  memory; answers are not persisted in the browser.
- **Metadata:** `topic_id`, `topic_label`, nullable `topic_custom`, nullable `duration_goal_seconds`
  (`null` = No limit; `start_practice_session` options send it explicitly, an absent value means the
  default 600),
  `active_duration_ms`, `started_at`, `is_clock_running`. `start_practice_session` takes optional
  topic/time options validated in Rust; an open session is resumed with its saved options. Topic
  openings are local and vary. `set_practice_clock(session_id, running)` checkpoints a monotonic
  active clock and returns the snapshot. The UI checkpoints every 15 s while Talk is open, pauses on
  leaving Talk or pausing the mic, and extrapolates for display. App exit checkpoints; startup
  restores the clock paused; a crash may lose up to one interval. `FinishedPracticeSession.duration_ms`
  is active time, returned with topic and goal.
- `get_personal_profile` / `save_personal_profile`: optional `name` (at most 40 characters, used only in
  the Start greeting and removed before the profile reaches a provider), `role`, `stack`,
  `interests`, `goals` (each at most 150 characters). Profile and topic are delimited data in provider instructions and
  count toward context limits. Profile terms supplement the effective STT glossary without changing
  the editable list.
- Memory phrase records carry optional `session_topic`; the source line shows topic and date when
  provenance exists.

### 7.1 Write, then speak (F11)

- `start_practice_session` also takes `practice_mode`: `voice` (default), `text_chat`,
  `write_then_speak`. Mode, phase and the frozen written-answer count are persisted.
- `PracticeSession` and `FinishedPracticeSession` add `practice_mode`, `practice_phase`,
  `written_turn_count`, `spoken_turn_count`. Phases: `writing`, `writing_review`, `speaking`,
  `speaking_review`; ordinary voice sessions start in `speaking`.
- `transition_practice_phase(session_id, phase)` returns the session. Writing needs at least one
  answer before review; write-then-speak goes writing review → speaking → speaking review after every
  original question was answered aloud. Other transitions, transitions during a pending answer and
  answers during review are rejected.
- Writing uses text input and the conversation provider, with no microphone, auto-listening or TTS.
  Entering review flushes the coaching queue; pending, failed and paused corrections stay visible and
  do not block the transition.
- The spoken stage rehearses the exact original questions in order. Rust derives them from the saved
  conversation and returns a neutral acknowledgement plus the next question with no provider call, and
  asks nothing after the final answer. Rehearsal is cued, not independent mastery evidence.
- Both stages keep absolute answer sequences and input provenance. Review shows written and spoken
  corrections separately; unfinished coaching is never a clean answer or proof of improvement.
  Reviews stop the active clock and release the warm microphone; "Say it again" stays available.
  Restoring a session keeps its phase and next question.

### 7.2 Practice my usual mistakes (F12)

- `start_mistake_practice()` returns a voice/speaking `PracticeSession` with `is_mistake_practice:
  true`, topic label `Usual mistakes` and five target answers. Other sessions return false (frontend
  legacy payloads default to false).
- Targets: non-archived mistakes whose rule (never `other`) holds at least two non-archived mistakes, regardless of due
  date, largest rule first, then recency. An empty pool returns an actionable error without a provider call or
  session.
- One bounded background-tier `claude` call (Sonnet; the Gemini conversation API is not
  used) prepares five distinct English questions. Output must reference known targets, stay bounded
  and not reveal the target wording.
- Generation runs outside the database/session mutex. Concurrent starts are guarded, failure permits
  retry, target identity/status is rechecked before commit. An open ordinary session must be finished
  first; an open mistake practice resumes its saved plan.
- Session, question snapshots and cue exposure commit atomically. Each accepted spoken or edited
  answer advances to the next saved question with no conversation-provider call. Typed answers and a
  sixth answer are rejected; coaching stays asynchronous and Finish works at any point. Practice never
  advances independent-use mastery.

### 7.3 On-demand word and phrase translation (F13)

- English is the source. A locally persisted native language defaults to `ru`; choices: `ru`, `uk`,
  `de`, `fr`, `es`, `it`, `pt`, `ja`, `ko`, `zh-Hans`, `ar`. Pair support and installed-model status
  come from macOS, not from this list.
- Commands: `get_translation_settings`, `save_translation_settings(settings)`,
  `get_translation_status`, `prepare_translation_languages`, `translate_text(request)`,
  `explain_text(request)`. All fail with `IpcError` (`download_required` tells the UI to offer
  "Prepare languages"). `explain_text` also returns an optional `example` sentence; one that is empty,
  over 300 characters or not English is dropped without failing the explanation.
- Both lookup commands take English `text` and optional surrounding English `context` (up to 500).
  `text` is a word or a short phrase of up to 8 whitespace-separated words and 120 characters; outer
  punctuation is trimmed, whitespace collapsed, internal punctuation (`,.;:!?"()`, apostrophes,
  hyphens) kept. Empty text, non-English letters and unsafe controls are rejected. The returned text
  and language must match the request snapshot.
- `translate_text` answers `text`, `native_language`, `translation` (nonblank, up to 600 characters).
  `explain_text` answers `text` and `english_explanation` (up to 500 characters, English). The UI shows
  the translation as soon as it arrives; the explanation is a separate call that may fail or arrive
  later without discarding the translation. Translated text never replaces practice content or enters
  conversation history.
- `apple-translation` is compiled and signed with the app, separate from `apple-conversation`;
  TranslationSession needs macOS 26+ (earlier: actionable unavailable result); English explanations
  need Apple Intelligence. On macOS no Gemini or `agy` call is made and nothing is counted in API usage.
- **Off macOS** (`translation_service` in `lib.rs` is the only place that chooses) the translation
  goes: local cache (`translation_cache`, keyed by lower-cased text and native language, written only
  after a valid answer, never expires) → Gemini `gemini-3.1-flash-lite` (a Flash-Lite model other than
  the conversation model, so its free-tier allowance is separate; structured output `{translation}`,
  thinking `minimal`, shared client and key, recorded in API usage) → on a Gemini quota or rate-limit
  error (429) only, the Claude CLI with the same schema (about 2 to 3 s, recorded as Claude usage).
  Other Gemini failures are returned and not retried on Claude. Status and language preparation report
  installed (nothing to download). `explain_text` stays unavailable. The frontend sets no timeout; the
  panel shows its pending state until the answer arrives.
- Lookups use two warm helper processes (`apple-translation serve translate` and `serve explain`)
  that exchange one JSON line per request, start lazily, are warmed at app start, and are killed and
  replaced after a crash, a timeout or an oversized answer; the explainer never delays a translation.
  Status checks and language preparation use one child per operation. Bounded input/output.
  Timeouts: status 15 s, translation 15 s, explanation 30 s, language preparation 300 s. No
  session/database lock is held during native work. A warm translation takes under 1 s on an M1 Pro.
- Preparing missing models needs an explicit action (a native SwiftUI window lets macOS ask for
  consent); settings changes never download silently.
- A valid lookup records cue exposure for the active session before native work (existing help/mastery
  exclusion) and never changes learning rules or scores an answer.
- Selection alone does no lookup. A visible "Translate" button appears next to a valid selection;
  every learning screen shares one opaque panel and keyboard path (Settings and the first run opt out);
  selections that are longer than the bound or editable are excluded, and the context sent is the
  selection's nearest block of text. Requests are invalidated when the text changes, the panel
  closes or the route changes, so a stale result never replaces a newer one. Practice audio stays
  usable.

## 8. Persistence

SQLite at `<app data>/english-trainer.sqlite3`. Tables:

| Group | Tables |
| :--- | :--- |
| Sessions | `sessions`, `turns`, `turn_input_sources`, `answer_help_uses`, `turn_feedback`, `attempt_comparisons`, `session_cue_exposures`, `session_phrase_recalls`, `mistake_practice_questions`, `coaching_failures`, `turn_steering` |
| Mistakes | `mistake_lessons`, `rule_cards`, `mistake_attempts`, `mistake_runs`, `rule_relapses`, `lock_ins`, `lock_in_attempts`, `debrief_self_fixes` (§9.4) |
| Phrase drill | `phrase_drills`, `phrase_drill_attempts` (migration 34, §9.4; translation columns migration 45) |
| Lesson of the day | `lessons` (migration 39): one row a day with the status of each step, the conversation session and the retell pace; `daily_phrase_items`: the day's phrases with their progress and the Build prompt (`build_prompt`, `build_prompt_language` migration 47: the native-language Build sentence, or the meaning with no language) |
| Memory | `mistakes`, `mistake_occurrences`, `phrase_cards` (`translation`, `translation_language` migration 46), `phrase_card_origins` (migration 46: one row per card and origin `phrase_of_the_day` with `lesson_day`, `debrief`, `other_app` or `check_in`; backfilled from `daily_phrase_items` and the card's Debrief turn), `review_events`, `memory_review_runs`, `memory_review_items` (with `is_cued`), `review_material_preparations` |
| Usage evidence | `turn_usage_assessments`, `learning_usage_events`, `learning_usage_counter_baselines` |
| Settings | `ai_settings`; `speech_settings` (`model_file`, empty until chosen; `keep_raw_audio`, default off; `live_transcript`, default on); `glossary_terms` (ordered, seeded once with 27 words); `personal_profile`; `translation_settings`; `translation_cache` (`text`, `native_language`, `translation`, `created_at_ms`) |
| Say it in English | `say_it_prompts` (migration 49): one row per written sentence with the target (`target_kind` phrase or rule, `card_id` cascading from `phrase_cards`, `rule_key`), its `source` (due, today, rule), the native-language `cue`, the reference `english`, the `used_wording`, and after the answer `answered_at`, `passed` and `input`; the learner's own sentence is never stored |
| API usage | `api_usage_days` (requests per Pacific day, source and model), `api_usage_last_limit` (last limit error per source) |

Session rows also carry the practice mode/phase columns and `is_mistake_practice` (default false).

`view_learning_memory` returns the phrase cards with their origins and stored translation, then fills
missing translations in the background (one run at a time). A run that saved at least one
translation emits `memory-translated { translated }`, and the open Memory list reads again.

- Migrations are additive and idempotent; tests cover upgrade from older schemas. The schema version
  is defined in the persistence schema module.
- Writes that change learning state (answer + source, review + schedule, assessment + evidence +
  projection) are single transactions.
- Raw audio is discarded after transcription unless "Keep raw audio" is on; then each answer is kept
  at `<app data>/recordings/<session>/<sequence>.wav` (owner-only; answers outside a session in
  `recordings/review/`), never uploaded, removed by "Delete kept recordings". Speech check recordings
  are kept on purpose in `<app data>/speech-check/` (§3). API keys are never stored in SQLite.

### 8.1 Notion export

| Item | Contract |
| :--- | :--- |
| Token | Sealed in `<app data>/notion-token.enc` like the Gemini key; never in SQLite, logs or errors |
| Tables (migration 51) | `notion_connection` (one row: page, workspace, database ids, last sync, last error), `notion_rows` (`kind`, `key`, `page_id`, content `fingerprint`), `installation` (random id, kept on disconnect) |
| Folder | The single page the connection sees; with several, the one titled English |
| Sent | Mistakes (sentence, better version, why, the question and the whole answer), phrases, one row per ended talk, and a "My English" page with goals, role, stack, frequent rules and totals. No audio, full transcripts, glossary or usage data |
| Row identity | `Key` is SHA-256 of the mistake key, the phrase, or the installation id with the session id; a row is looked up by it before it is created |
| Limits | At most 2.5 requests a second; 429 and 529 follow `Retry-After` up to three tries; creates are not retried |

## 9. Learning rules

### 9.1 Scheduling

- Mistake observations are stored from the first occurrence, but Memory listing, due count,
  conversation targets and spoken Memory review selection require `times_seen >= 2`. Distinct answers
  (including across sessions) count; identical feedback delivery is idempotent. Replacing feedback can
  reduce eligibility. Coaching is unaffected.
- **Schedule** (spoken recall only; there is no self-reported review): a miss ("need practice") →
  interval 1 day, status `learning`; a wording match ("remembered") → interval 2 → 4 → previous ×
  ease (4-365 days), ease +0.1 up to 3.0. `new → learning`; `learning → improving` once the interval
  reaches 4 days; a review never sets `stable`.
- Spoken recall (daily recall, Memory review) saves transcript wording evidence and the schedule change
  atomically. A match is transcript evidence, not mastery. The saved wording must appear as whole
  words in order; a phrase with "…" gaps matches when its pieces are said in order with at most 8 of
  the learner's own words per gap (`conversation/recall.rs`).
- **Memory review run:** up to six due items, answered in order. `start_memory_review` takes optional
  `warmup: true` to select up to three due phrases for a new run; either route resumes an existing run
  intact. `start_item_review(item_type, item_id)` starts a run of that one non-archived item with a
  safe cue (mistakes seen at least twice), even when it is not due. The run is marked on demand
  (`memory_review_runs.is_on_demand`, schema v22, old rows 0): opening it changes no schedule, and
  its answer skips only the "still due" check (archived and changed items are still rejected), then
  is scored and scheduled like any review answer. An open run is returned unchanged. Safe nonempty saved cues are required for eligibility. A skipped item closes without a
  score, keeps its schedule, stays due, and its wording stays hidden. The first answer to an item is
  the one saved; later tries are practice only. A restored run with all items answered or skipped
  enters a closing state; warm-up cannot start the conversation until the finish write succeeds
  (failure offers Retry finish).
- **Review material (F10):** `prepare_review_material(run_id, retry?)` prepares one batch outside the
  session lock with `ReviewMaterialEngine`: `gemini-3.8-flash-high`, 90 s process / 85 s CLI bound,
  one request, no automatic retry, schema in the prompt. Only snapshot positions, target wording and
  usage notes are sent. SQLite caches `pending | ready | failed`; ready and failed survive restart,
  retry retries a failure, an interrupted pending job restarts, late results cannot revive an ended
  run. Cues, recording, Skip and End stay usable meanwhile.
- Generated JSON has exactly one situation and model sentence per requested position, no unknown
  fields. Situations: plain English, at most 500 characters / 60 words, must not contain the target.
  Examples: at most 600 characters / 80 words, must contain the target as wording evidence in a
  sentence. An invalid batch fails wholly with a recoverable typed error.
- `get_review_material(run_id)` is read-only: situations when ready, model answers only after the first
  answer is saved. `reveal_review_phrase(run_id, position)` persists `is_cued` for the current
  unanswered item before returning its hint; a failed write reveals nothing. Cued recall never grants
  independent-use evidence. Listen and Shadow after a result reuse the practice-only retry path and
  never submit a second score or schedule change.
- **Archive** hides a phrase or mistake from Memory and every queue (status `archived`, never due) and
  keeps history. Saving an archived phrase again, or Eva's notes catching an archived mistake again,
  restores it (`learning` / `new`). **Delete** removes the item and its evidence; the UI asks first.

### 9.2 Usage review and mastery (frozen subsystem)

1. **Eligibility:** saved first-pass answers 1 and 2, and every saved first-pass answer that directly
   follows a steered question (Eva's question that carried a phrase or mistake target, §6.1; a
   `rule` steering row makes no answer eligible, the rule is not graded). Retries, drills,
   typed and edited answers, mistake practice and write-then-speak sessions are excluded. At most 3
   non-archived candidates created before the session start (mistakes with earlier occurrences,
   phrases with provenance outside the session), 2+ words, ≤ 300 characters. For a steered answer the
   steered target is the first candidate when it passes these rules, so it is never cut by the limit.
   Which answer followed which steered target is saved when the steering reply commits, in
   `turn_steering(session_id, sequence, item_type, item_id)` (schema 25, `item_type` also `rule` from
   schema 27, keyed by the turn whose
   question steered; the answer is `sequence + 1`; removed with the turn).
   **Trigger:** `finish_practice_session` queues one background job per session
   (`UsageReviewQueue`, own worker thread, never on the turn path and never delaying the wrap-up).
   The job reviews every eligible answer that has no saved assessment with one `UsageReviewEngine`
   call (`review_usage_batch`, up to 12 answers per call; the legacy `agy` adapter reviews them one
   by one). An answer whose findings do not validate stays unreviewed. A failed run is retried once
   after 60 seconds, then given up; a used-up quota waits 30 minutes without using a try. Each run
   emits `coaching-updated`. There is no manual trigger and no command to start a review. At startup the queue is refilled with
   the sessions finished in the last 7 days that still have an eligible answer without an assessment.
2. **Source rejection:** reject a target whose wording appeared in the opening question, the preceding
   AI reply/question, earlier saved feedback or the question scaffold. Targets with a cue exposure at
   or before the answer time stay candidates, but their correct use is recorded as with help (3).
   No eligible candidates → an empty assessment is saved
   without a provider call.
3. **Review:** answers that used help are reviewed like the others. `UsageReviewEngine` returns per
   target `correct | incorrect | uncertain`, confidence
   and a contiguous transcript excerpt (≤ 500 characters). Rust re-validates: confidence ≥ 0.9; the
   excerpt is an exact transcript substring containing the normalised target words; incorrect use must
   quote the full target (or full original mistake wording). One in-flight review per turn. A
   confident `correct` for an answer that used help, or for an item cued before the answer, is stored
   as outcome `with_help` (`UsageOutcome`, a new value of the same text column, so older rows stay
   valid). The provider cannot report `with_help`. Only `correct` counts as independent success:
   `times_used_on_own`, `times_correct_afterwards`, streak, status, relapse and Eva's sunshine all
   read `correct`, so `with_help` events change none of them.
4. **Progression:** `times_correct_afterwards` counts distinct sessions with accepted correct evidence
   (plus a fixed pre-migration baseline). Streak = accepted correct sessions on separate days after the
   latest relapse. `new → learning` on first success; `learning → improving` after 2 sessions on
   separate days; `improving → stable` after 3 sessions on separate days, in 3 distinct weekly
   buckets, spanning at least 21 days. `archived` never changes.
5. **Relapse:** accepted incorrect use, or a repeated known correction in saved conversation feedback,
   resets status to `learning`, interval to 1 day, due at the original answer time, and the streak to
   0. Feedback-origin relapse events are idempotent and removed if the feedback is detached.
6. Commit re-checks the answer and target identity/status/provenance and saves assessment, events,
   counters, projection and cue exposure atomically. Duplicate reviews return the first assessment.
   Evidence describes transcript wording, not pronunciation or certified proficiency.

### 9.3 Eva growth

`get_eva_growth` reads the saved sessions; nothing is stored apart from them and it is never on the turn
path. Rust owns every rule (context `eva_growth`).

- **Drops** = for each session, speaking minutes rounded to the nearest minute (the rule of
  `get_speaking_activity`, text chat excluded) + 5 sunshine for each saved phrase used on the
  learner's own in a session (an independent success as in §9.2, counted once per phrase per
  session).
- **Stages**: Seed 0 · Sprout 10 · Two leaves 30 · Bud 60 · Bloom 100 · Full bloom 150. After 150
  Eva stays in full bloom.
- **Nap**: nothing spoken and no sunshine today or yesterday (local days) after drops were earned;
  the first talk wakes her. Nothing is lost.
- **Result**: `drops`, `stage` (0–5), `stage_floor`, `next_threshold` (none in full bloom),
  `napping` and today's gains: one speaking row per session today (drops, topic) and one sunshine
  row per phrase today. Progress is kept while Show growth is off; the switch only hides it
  (`english_trainer_eva_growth` in `localStorage`).
- The UI reads it again when a session completes and when the learning memory changes.

### 9.4 Mistakes (M1)

Behaviour: [PRODUCT_SPEC §9](PRODUCT_SPEC.md#9-mistakes). Rust owns every rule; the frontend shows
state and collects answers.

**Rules.** A fixed list of rule keys, versioned in Rust (`mistakes/domain/rules.rs`), each with a
title and a one-line summary: `past_simple_vs_present_perfect`, `past_perfect`, `present_simple_vs_continuous`,
`future_forms`, `conditionals`, `subject_verb_agreement`, `articles`, `prepositions`,
`question_word_order`, `embedded_question_order`, `word_order`, `plural_and_countable`,
`comparatives`, `gerund_vs_infinitive`, `modal_verbs`, `word_choice`, `collocation`, `other`.
`other` never counts as "back again" and is not grouped with itself across mistakes.

**Data** (additive migration):

| Table | Holds |
| :--- | :--- |
| `mistakes` + columns | `rule_key` (null until the lesson is ready), `ladder_step` 1–4 (default 1), `fixed_at`, `step4_pass_days` |
| `mistake_lessons` | `mistake_id` PK, `state` `pending · ready · failed`, `explanation`, `contrast_json`, `examples_json`, `word_json` (nullable), `gaps_json` (word ranges of the corrected sentence), `accepted_json` (up to 4 accepted rewrites), `situations_json` (2 new questions for step 4), `calque_json` (nullable `{ phrase, language }`), `failures`, `updated_at` |
| `rule_cards` | `rule_key` PK, `title`, `summary`, `body`, `examples_json`; prepared once per rule, reused |
| `mistake_attempts` | `id`, `mistake_id`, `run_id`, `step` (0 = Choose, 1–4 = ladder), `input` `typed · spoken`, `answer`, `outcome` `pass · miss · checking · retry`, `checked_by` `local · ai`, `created_at` |
| `mistake_runs` | practice runs: `id`, `kind` `due · one · rule`, `rule_key`, items snapshot, `finished_at`; an open run resumes intact; one opened 7 days or more after it was created is closed and planned afresh |
| `rule_relapses` | `rule_key`, `session_id`, `sequence`, `created_at` |
| `lock_ins` | one per conversation: `id`, `session_id` UNIQUE, `items_json` (snapshot of up to five items: `mistake_id`, `rule_key`, `question`, `said`, `corrected`, `gaps`, `accepted`, `lesson_line`), `created_at`, `finished_at` |
| `lock_in_attempts` | `id`, `lock_in_id`, `round` 0–4 (0 = Fix it), `mistake_id`, `try_number` 1 or 2, `input` `typed · spoken · shown` (`shown` = Show me, `answer` empty), `answer`, `passed`, `created_at`; UNIQUE per `(lock_in_id, round, mistake_id, try_number)` |
| `debrief_self_fixes` | the Debrief's Fix it yourself first, one per answer: `session_id`, `sequence`, `mistake_id`, `input` `typed · spoken · shown`, `answer`, `passed`, `new_step` (null unless a hit moved the ladder), `created_at`; PRIMARY KEY `(session_id, sequence)`; the first row is final |

Existing `mistakes.times_seen` and the dedupe by `normalized_key` stay; the Memory eligibility rule
(`times_seen >= 2`, §9.1) no longer applies to Mistakes, which lists every non-archived mistake.
Spoken Memory review no longer selects mistakes (one scheduler per item): `mistakes.next_review_at`
is the due time of the Mistakes ladder. Phrases are unchanged. Lessons are prepared by
`providers::run_background_json` (one pinned `claude` call per batch); relapses are found when a
lesson is saved, from the rule, for every mistake that has an earlier mistake with the same rule.

**Lesson preparation.** After each coaching batch saves feedback (§6.1), the new mistakes join a
lesson queue derived from SQLite (`mistake_lessons.state = pending` or missing, fewer than 2
failures). One worker, batches of at most 5 mistakes, one `claude` call per batch (background tier,
Sonnet, "do not use any tools or commands", schema via `--json-schema`). Input per
mistake: Eva's question, the learner's sentence, the corrected sentence, the review's explanation
and the rule list. Output per mistake: `rule_key` from the list, explanation (≤ 300 characters),
contrast (two labelled sentences), two examples (≤ 120 characters each), optional word
`{ word, meaning }`, gap ranges that cover the changed words (kept when they add at most 3 other words; otherwise the
gaps are the changed words found by a local word diff), up to 4 accepted rewrites,
two step-4 questions that need the rule and do not contain the corrected wording, and an optional
`calque_source` (the native-language phrase a calque copies; kept only in the native language's
script, 1–8 words, ≤ 60 characters, and never for a tense or agreement rule; the crutch judge returns
the same field for `calque` verdicts only, stored in `crutch_verdicts.calque_json`). Each mistake is
validated alone; a bad entry costs only its own lesson. Missing `rule_cards` rows for returned keys
are prepared in the same call. Quota pause and retry follow coaching (§6.1). Lessons never block
Talk, the wrap-up or a practice run.

**Checking.**

- Step 1 and 2 locally: lowercase, strip punctuation, expand common contractions, collapse spaces;
  pass when equal to the corrected sentence (step 2: or to an accepted rewrite).
- Step 2 "Check it" and step 4: one background `claude` call per answer (same tier), result `pass ·
  miss` plus one sentence, saved to `mistake_attempts`; the run moves on while `checking`. A failed
  check stays `checking` with Retry and changes no schedule.
- Step 3 locally: the corrected wording as whole words in order (the recall matcher of §9.1).
- A retry after a miss is saved with `outcome = retry` and changes nothing.

**Schedule.** Pass at step n → step min(n+1, 4), due in 1, 3, 7 or 14 days for n = 1…4; miss →
same step, due next local day. Step 4 pass on a new local day increments `step4_pass_days`; at 2
the mistake is fixed (`fixed_at`), leaves the due queue and stays listed. A run takes up to six due
mistakes, the most frequent rule first, one exercise each. A mistake without a ready lesson, or at
step 1 without usable gaps, gets Choose (step 0): a pass or a miss keeps the ladder step and makes
it due the next local day. Step 4 without situations falls back to step 3. Every exercise view
carries `said`; Choose also carries `options`, the two versions in a fixed order per mistake.

**Back again.** When saved feedback yields a mistake whose `rule_key` (once its lesson is ready) is
not `other` and already has another mistake, a `rule_relapses` row is written and every open
mistake of that rule returns to step 1, due now; fixed ones stay fixed. Idempotent per answer.

**Commands** (all through `IpcError`): `list_mistake_groups`, `get_mistake(id)`,
`get_rule_card(rule_key)`, `start_mistake_run(kind, id?, rule_key?)`, `check_mistake_answer(run_id, position)`, `get_mistake_run(run_id)`,
`answer_mistake_step(run_id, position, answer, input)`, `retry_mistake_check(attempt_id)`,
`finish_mistake_run(run_id)`, `archive_mistake(id)`, `retry_mistake_lesson(id)`. Rust emits
`mistakes-updated` after a lesson batch or a background check.

**Lock it in** (PRODUCT_SPEC §7.1) lives in the same context (`domain/lock_in`, `lock_in_view`,
`service/lock_in_service`, `infra/lock_in_store`) and keeps its own tables; `mistake_attempts` stays
the Mistakes run's. Commands: `get_lock_in(session_id)` returns the offer (`null` without open
mistakes) with the previews, the cheat sheet per rule, the phase `not_started · in_progress · done`,
the round and the minutes; `start_lock_in(session_id)` creates or resumes the one lock-in of that
conversation and returns the card to answer; `answer_lock_in(lock_in_id, answer, input)` returns the
result of that answer and the next card, or the summary after the last one;
`show_lock_in_answer(lock_in_id)` is Show me: valid only while the next card is the Fix it round, it
records a failed attempt with `input` `shown` and returns the same shape as `answer_lock_in`.
The offer and the view carry `has_fix_round` and the round may be 0.

**Lesson of the day** (PRODUCT_SPEC §9.6a) is the `lesson` context (`domain`, `ports`, `service`, `infra`, `commands`).
Rust owns the order and the statuses; the frontend sends what the learner finished. Commands: `get_lesson` returns
today's lesson or `null`; `start_lesson` creates it or returns it; `complete_lesson_step(step, session_id?,
words_per_minute?)` completes the current step (Talk needs the session, Retell the pace); `skip_lesson_step(step)`
skips it, and skipping Talk makes Debrief and Lock it in not needed. `finish_retelling` accepts one or three rounds.

- *Selection:* mistakes with an occurrence in the conversation, not archived and not fixed, at most
  five, ordered by a rule with more than one mistake in the conversation, then a rule with a
  `rule_relapses` row for it, then the `RULES` order, then the answer order. The items are
  snapshotted at start; before that the offer is recomputed on every read.
- *Explanation and context:* each item snapshots the whole lesson explanation and contrast (the
  Debrief explanation and no contrast while the lesson is not ready) and the sentence of the
  learner's answer around `said` (`answer_context::context_of`, read from `turns.user_transcript`;
  `null` when not found). A missed Write it returns `typed_diff` of the typed words against the
  version to keep.
- *Gaps:* the changed words of `words::changed_word_indexes(said, corrected)`; for a pure deletion
  the corrected word where the two sentences first differ.
- *Fix it:* `domain/self_fix` builds the prompt from a snapshotted item: the said fragment split on
  whitespace with the words that `changed_word_indexes(corrected, said)` flags (for a pure
  insertion the words on both sides of the gap), and a hint kind (`HintKind`) from the rule
  (tense, agreement, article, preposition, word order, word form, verb form, word choice,
  collocation) or, without a rule, from the word diff (same words in another order, only
  articles, only prepositions, a tense auxiliary or `-ed`, else grammar). Each kind has one label
  and one line that never holds the answer. `is_self_fixed` passes `same_sentence` with the
  version to keep or an accepted variant; spoken input also passes `said_in_order` on any of them
  or `said_close_enough` on the version to keep. A record has
  the fix round when it has no attempts or an attempt with round 0, so a lock-in already in
  progress never goes back to it.
- *Cards:* round 0 takes every item once with no second try; round r from 1 takes every item once
  in order, then a second try for each item whose first try missed; the order is computed from the attempts, so resume needs no cursor. Checks reuse
  `domain::answer` (Choose and Fill by sentence or gap words, Write by sentence or accepted
  variant, Say by `said_close_enough`); no AI. A missed spoken Say it, here and in a mistake run
  (`ExerciseResult.said`), returns `said`, the spoken words diffed against the version to keep
  (`typed_diff`), shown in the same marks as a typed miss.
- *Spoken tolerance* (`domain/spoken_match`, Say it in Lock it in and mistake runs, a spoken Fix
  it): the recogniser can slip on words that are not the point of the card. After `normalize`, the
  version to keep must be said in order inside the answer, and every word of its `gaps` must be said
  exactly. Outside the gaps at most 2 slips are allowed in total. A slip is a singular/plural pair
  (`service`/`services`, `box`/`boxes`; both forms at least 3 letters), a dropped article
  (`a`, `an`, `the`) or an extra one. Any other missing, extra or changed word fails. Typed rounds
  stay strict (`same_sentence`).
- *Finishing,* in the transaction that saves the last attempt: each unfixed item's `ladder_step`
  becomes `max(current, 1 + consecutive first-try passes of rounds 2, 3, 4 + 1 for a first-try
  pass of round 0)` capped at 4 and
  `next_review_at` the next local day start; fixed mistakes are untouched.

**Fix it yourself first in the Debrief** (PRODUCT_SPEC §7) is `service/self_fix_service` over the same
`LockInStore`. The turn's mistake is the open, non-target candidate of the lock-in loader whose
occurrence sequence matches, built with the same item (explanation, contrast, accepted variants,
context) as Lock it in; without one every command returns `null` and the card is unchanged.
`get_debrief_self_fix(session_id, sequence)` returns `{ prompt, result }` (`result` `null` until
answered) and `answer_debrief_self_fix(session_id, sequence, answer?, input)` stores the first
answer (`answer` absent is Show me) and returns the same shape; answering again returns the stored
result unchanged. The check is local with no provider call. A correct first answer applies
`ladder::schedule(progress, progress.ladder_step, true, …)` in the transaction that stores the row,
saves the new step, and emits `mistakes-updated`; a miss or Show me changes no schedule.

**Rehearse** (PRODUCT_SPEC §7.2) is the `phrase_drill` context (`domain · ports · service · infra ·
commands · error`). It drills the conversation's Debrief words one phrase at a time. It keeps its
own tables (migration 34), touches no schedule, Memory or Mistakes row, and calls the AI only in the
background worker.

| Table | Columns |
| :--- | :--- |
| `phrase_drills` | `(session_id, phrase_key)` PK, `position`, `phrase`, `said` (nullable), `status` `pending · ready · failed`, `content_json` (nullable), `updated_at`, `translation_language` and `translation` (nullable; the Learn it translation cached for that native language); one row per Debrief word (`conversation::domain::pick_debrief_words`, at most 5, same order) |
| `phrase_drill_attempts` | `id`, `session_id`, `phrase_key`, `step` `learn · fill · say`, `try_number` 1 or 2, `passed`, `created_at`; UNIQUE per `(session_id, phrase_key, step, try_number)` |

- *Content* per phrase, in `content_json`: `meaning`, `when`, `not_when`, 2–3 `examples`, `forms`
  (accepted forms, the base phrase included), `gap { before, answer, after }` and `question`. It is
  generated in the background by `providers::background::run_background_json` (`claude`, Sonnet;
  `agy` only if Claude is missing) after coaching lands and when a conversation finishes
  (`finish_practice_session` kicks the worker), never on the turn path. A phrase is rejected when any
  text is empty or over 200 characters; the examples are not 2–3, are duplicated or contain none of
  the forms; a form is empty or over 6 words; `gap.answer` is not one of the forms (normalised), the
  gap has no text around it, or the filled sentence equals an example; the question does not end
  with "?" or contains the phrase or a form. An unknown phrase in the reply is ignored, a missing
  one is rejected and the row becomes `failed`. The worker emits `phrase-drills-updated
  { session_id, state }` when it saves a drill and when a retry resets one.
- *Commands,* thin, returning `IpcError` only. `start_phrase_drill(session_id: Option<u64>)` returns
  `PhraseDrillView { session_id, state, items, attempts, next }` with `state` `preparing · failed ·
  ready · empty`; items, attempts and `next` are filled only when `ready`. With a session id: that
  conversation's drill; with `null`: the latest conversation started in the last 14 days whose ready
  drill is not finished (`empty` when none). `answer_phrase_drill(session_id, item, step,
  try_number, answer)` returns `PhraseDrillAnswered { passed, diff, words, heard, expected,
  comes_back, next }`. `retry_phrase_drill(session_id)` resets a failed drill, kicks the worker and
  returns the view.
- *Items* are the session's ready drills, snapshotted at the first attempt. The gap's answer is never
  sent; `expected` comes back only with the result.
- *Run order* is pure and computed from the attempts, so reopening needs no cursor. Steps: for each
  item Learn, Fill, Say (try 1); then, for each Fill or Say whose try 1 missed, in run order, try 2.
  `next` is the first step without an attempt, `null` when the run is finished. An answer for any
  other step is `invalid_request`, as is an empty or over-long (400 characters) answer. Learn is
  answered with an empty answer.
- *Checks* are local, with no AI. Fill compares the typed words with the accepted forms and returns
  `diff` (`mistakes::domain::typed_diff`, marks `kept · wrong · missing`) and `expected`. Say checks
  the transcript word by word against the phrase and its forms and returns `words` (`said` per
  word of the base phrase), `heard` and `expected` (the base phrase). A first-try miss of Fill or
  Say sets `comes_back`; a second try never does. `first_try` of an item is true when its try-1
  Fill and Say both passed.

### 9.5 Progress

`get_progress` reads the saved sessions and mistakes; nothing is stored apart from them, there is no AI
call and it is never on the turn path. Rust owns every rule (context `progress`). It covers the last
eight local calendar weeks (Monday first, the current one included), only finished conversations (mistake
practice left out). A week without such a session is a gap (`null`), never a zero.

- **Mistakes per 100 words**: `mistake_occurrences` with a rule over the words in the learner's answers
  of that week, with the per-100 rate of the habits (`learning/habits.rs`).
- **Easier lately**: the rule with the largest drop between the first and the last four weeks (at least
  two mistakes in the first four). **Still comes back**: the other rule seen in the most weeks (at least
  three). "Something else" is never named. Each carries one real wording and its more natural form.
  Easier lately also carries an optional **after**: the latest later answer of the learner's own that
  used the rule correctly. First choice is a turn that followed a `turn_steering` row of kind `rule`
  for that rule, has a `turn_feedback` row (coached) and no `mistake_occurrences` row of that rule;
  else the latest `mistake_attempts` row with `outcome = 'pass'`, `input = 'spoken'` and step 3 or 4
  in a `mistake_runs` run of kind `rule` for it. The text is the whole answer cut at 220 characters.
- **Words in your own speech**: saved phrases used on the learner's own in a session (an independent
  success as in §9.2), counted once per phrase per week, and the latest three with their date.
- **Everyday words**: the habit words of `top_habits`, each with its weekly rate; a week under 50 words
  is a gap.
- **Phrases you lean on**: the active `crutch_targets` row and the latest done ones (at most three,
  active first), each with its weekly uses per 100 words of the learner's answers; a week under 50
  words is a gap.
- **Speaking**: whole minutes of `active_duration_ms` (text chat excluded) and the average answer length
  of the wrap-up stats.

## 10. IPC

- Every Rust type crossing `invoke()` has a TypeScript counterpart updated in the same commit (the
  frontend's generated/decoded IPC layer, see [engineering/FRONTEND.md](engineering/FRONTEND.md));
  fields stay `snake_case`.
- Errors cross IPC as typed values with a `code`; the UI branches on codes, never on messages.
  `IpcErrorCode` also carries session and database failures (`busy`, `invalid_session`,
  `database_error`).
- Long-running commands are `async` and run blocking work with `spawn_blocking`.
- Commands by area (the Rust command registration is the complete list):
  - Speech: `transcribe_audio`, `transcribe_partial`, `transcribe_rescue`, `get_speech_settings`,
    `save_speech_model`, `save_keep_raw_audio`, `list_speech_models`, `get_speech_engine_status`,
    `get_glossary`, `save_glossary` (trimmed, deduplicated ignoring case, at most 200 words of 40
    characters), `get_kept_recordings`, `delete_kept_recordings`, `get_speech_check`,
    `save_speech_check_recording` (raw WAV, header `x-sentence-index`),
    `delete_speech_check_recordings`, `run_speech_check` (model files, `include_prompt`, progress
    channel), `get_speech_model_offer`, `download_speech_model` (progress channel),
    `cancel_speech_model_download`. Failures are `TranscriptionError` or `ProviderError` values.
  - Settings and setup: `get_setup_diagnostics`, `get_ai_settings`, `save_ai_settings`,
    `set_dock_icon`, `get_api_usage`, `get_speaking_activity` (minutes spoken per local day over the last
    190 days, from `sessions.active_duration_ms`, text chat excluded), `get_eva_growth` (§9.3), `get_progress` (§9.5), `prewarm_conversation_provider`, Gemini key commands (§5.1),
    translation commands (§7.3), profile commands (§7).
  - Practice: `generate_follow_up`, `start_practice_session`, `get_active_practice_session`,
    `send_practice_turn`, `cancel_practice_reply`, `get_practice_dialogue`, `finish_practice_session`,
    `set_practice_clock`, `transition_practice_phase`, `start_mistake_practice`, `retry_practice_turn`,
    `retry_answer_coaching`, `prefetch_answer_plan`,
    `rescue_answer`, `record_answer_help_used`.
  - Wrap-up: `get_session_wrapup`.
  - Memory: `get_daily_recall_plan`, `submit_daily_recall`, `save_phrase_card`, `delete_phrase_card`,
    `delete_mistake`, `archive_learning_item`, `get_learning_memory`, `view_learning_memory`,
    `start_memory_review`, `start_item_review`, `get_memory_review`, `submit_memory_recall`,
    `skip_memory_review_item`, `finish_memory_review`, `prepare_review_material`, `get_review_material`, `reveal_review_phrase`,
    `get_memory_usage_evidence`.
    The library commands (`save_phrase_card`, `delete_phrase_card`, `delete_mistake`,
    `archive_learning_item`, `get_learning_memory`, `view_learning_memory`, `get_memory_usage_evidence`)
    belong to the `learning` context and fail with `IpcError`; `view_learning_memory` also records that
    the saved cues were shown. A phrase card reports `times_used_on_own`: the sessions with an
    independent correct use (confidence at least 0.9); cued and helped answers never count. It also
    carries `kind` (`phrase | phrasal_verb | linking_phrase | pattern`), computed on read by
    `learning::phrase_kind` from the wording (a placeholder such as sb, sth, someone, something or X
    makes a pattern; a listed connector a linking phrase; a verb plus up/out/off/on/in/down/over/back/
    away/through/around a phrasal verb) and never stored.
    The review and usage commands (`start_memory_review`, `start_item_review`, `get_memory_review`, `submit_memory_recall`,
    `skip_memory_review_item`, `finish_memory_review`, `prepare_review_material`,
    `get_review_material`, `reveal_review_phrase`) belong to the `learning` context too and fail with
    `IpcError` (`ReviewService`); `finish_memory_review` returns nothing. The usage review has no
    command: `UsageReviewService` runs from `UsageReviewQueue` (§9.2). The daily recall
    plan, the review cue ledger and mistake candidates are read through the same context, while the
    commands `get_daily_recall_plan`, `submit_daily_recall` and `start_mistake_practice` stay with the
    conversation, which gates them on the open session.
- **API usage:** neither Gemini, `agy` nor `claude` reports remaining quota, so requests are counted where sent
  (Gemini stream adapter, `agy` and `claude` runners; Claude counts are stored but not shown) and limit errors where they arrive (Gemini 429: bounded
  `error.message`; `agy`: the quota line and the reset moment such as "Resets in 4h44m53s"). Events go
  over a channel to a writer thread, so counting never delays a reply. Days are Pacific dates
  (daylight saving implemented by hand); counts older than 14 days are dropped. `get_api_usage`
  returns today's counts, the last Gemini limit error, the last `agy` quota error and the next Pacific
  midnight; Settings > Usage shows them with a link to the AI Studio usage page.
- **Dock icon:** `set_dock_icon(icon: "eva" | "dark" | "light", stage: number | null)` swaps the running Dock tile via
  `NSApplication.applicationIconImage` (no-op off macOS). The choice is a localStorage preference
  re-applied at launch and whenever the style or Eva's stage changes; `eva` with a `stage` (0 to 5, null
  while growth is hidden or for the other styles) swaps in the tile `dock-eva-<stage>.png`, `eva`
  without one restores the bundle icon (Eva with her sprout on sky blue), `dark` and `light` swap in
  the Icon board's Dark and Tinted styles and ignore the stage. The six Eva tiles reuse the bundle
  icon source with the plant geometry of `shared/ui/eva/plant.tsx`. The SVG sources live in `apps/desktop/assets/icons/`;
  `bun run build:icons` renders them and runs `tauri icon` for every size.

## 11. Setup diagnostics

`get_setup_diagnostics` reports paths and readability of `whisper-cli`, `whisper-server` (with whether
the model is kept loaded and why not), the Whisper model (available, downloading, missing or unreadable) and `claude`, the database path, and the
bounded, plain-text default model name from the local `agy` settings file (nothing else from it). It
never proves authentication, transcription quality or microphone permission, and never starts capture
or a provider request. Apple model availability and Gemini key presence (never the key) are reported
by their own status commands.

## 12. Latency

Primary metric: end of learner speech → first AI audio.

| Stage | Budget (p50) |
| :--- | :--- |
| End of turn (button or VAD) | ≤ 0.2 s (button) / pause setting (VAD) |
| Transcription of a 15 s answer | ≤ 1.5 s |
| Provider first token | ≤ 1.0 s |
| First sentence to audio start | ≤ 0.3 s |
| **Total** | **≤ 2.5 s p50, ≤ 4 s p95** |

Each stage is measured in the app and shown in a debug panel; deep feedback is outside the budget.
Synthetic benchmarks record timings and error categories only, never personal transcripts.

## 13. Privacy and permissions

Nothing is requested at install or at launch. Each request follows a learner's action whose screen
says what macOS will ask, and a refusal leaves the rest of the app working. Settings › Permissions
shows the state and purpose of the four requests in the first table (`get_system_permissions`, status
only).

| Permission | Requested when | Needed for | After a refusal |
| :--- | :--- | :--- | :--- |
| Microphone | Allow Microphone in setup, or the first recording | Speaking practice | Typed practice, Memory, Mistakes and Eva's voice work; conversations need it |
| Notifications | Nudge me is on and the card is off | Nudges as notifications | The menu-bar panel, the widget and the card |
| Focus status | Nudge me and the card are both on | Holding the card while Focus is on | The card still appears; Focus does not hold it |
| Accessibility | Words from other apps is turned on, or Allow access is pressed | Reading the selection when the shortcut is pressed | The panel offers a field to type the word |

| Used without a macOS request | For |
| :--- | :--- |
| Entitlement `com.apple.security.device.audio-input` | The microphone under the hardened runtime; the app's only entitlement |
| Widget sandbox, read-only exception for the app's `widget/` folder | The widget's phrase of the hour |
| Network (outgoing) | Gemini, Notion once connected, the model and voice downloads, the providers' own CLIs; `whisper-server` listens on 127.0.0.1 only |
| Idle time, other apps' microphone use, the front app's bundle id, window bounds | Choosing the moment of a nudge; read every 15 s, also while nudges are off, and never stored |
| Global shortcut | Words from other apps, bound only while it is on |
| Clipboard | Words from other apps when an app shares no selection |

Not used: files and folders outside the app's own data folder, Screen Recording, Input Monitoring,
Automation, Contacts, Calendar, Keychain, login items.

- macOS attributes the file access of a child process to the app. `claude` opens the manifest of every
  registered plugin marketplace, and one kept in a Desktop folder makes macOS ask for the Desktop.
  Every `claude` process therefore gets an empty plugin root (`CLAUDE_CODE_PLUGIN_CACHE_DIR`) inside
  its temporary workspace. The legacy `agy` has no such switch: it reads the skills linked in
  `~/.agents/skills`, so a link into a Desktop folder still triggers the question where only `agy` is
  installed or it is the saved conversation provider.
- The app is ad-hoc signed: macOS identifies it by the hash of the build, so a grant can be asked for
  again after an update. Only a Developer ID signature removes that.
- With Accessibility access, the app reads the focused element's selected text and value only when the word
  shortcut is pressed; when an app shares no selection it posts ⌘C, reads the plain text and puts
  every previous clipboard item back at once. The capture stays in memory until the next one;
  nothing is written unless the learner presses Save, which stores only the phrase and its meaning.
- Audio is transcribed locally and discarded by default; failed transient attempts stay in memory for
  retry until reset or close. Kept answers (Settings > Privacy) and speech-check recordings are the
  only stored audio: local, opt-in, deletable.
- Only the transcript and minimal context go to the selected provider. The Gemini free tier allows
  Google to use prompts for product improvement and human review; Settings shows this notice.
- Local data: sessions, transcripts, Learning Memory and settings in SQLite; device ID in WebView
  storage; Gemini key in an encrypted, owner-only file in the app data folder.

## 14. Testing

- Rust unit tests beside the code for parsers, validation, scheduling, migrations and transactions.
- Fake providers at the edge: `ENG_TRAINER_CLAUDE_BIN` for `claude`, `ENG_TRAINER_AGY_BIN` for legacy `agy`; a fake conversation provider and a
  temporary SQLite database for the pipeline test in `apps/desktop/src-tauri/tests/`.
- Live provider checks are `#[ignore]` and run explicitly with synthetic input only. The bundled
  translation helper has one such check (`real_bundled_helper_translates_and_explains_a_phrase_on_device`; needs
  macOS 26+, installed English/Russian models and Apple Intelligence; downloads nothing).
- `bun run verify` runs frontend types/lint/unit tests, Rust format/Clippy/tests and Playwright
  scenarios. `bun run test:e2e` exercises the real UI with typed fixtures at the Tauri IPC boundary and
  synthetic browser audio; unknown fixture commands fail the scenario. CI requires these before
  packaging; failures keep screenshots, traces and an HTML report.
- Manual checks on a physical Mac are required for microphone, STT quality, TTS, native download
  consent, translation relevance and perceived latency; a green automated suite does not prove them.
