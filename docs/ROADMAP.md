# Roadmap

What is built, what is left, and what comes next. Behaviour is in [PRODUCT_SPEC](PRODUCT_SPEC.md);
detail of each built feature lives in the code, its tests and git history.

## Goal

Practise **spoken** English every day. The MVP is done when the learner can pick a topic and hold a
natural spoken conversation in which:

1. the AI starts answering within ~2 s of the learner finishing a sentence;
2. technical and personal vocabulary is transcribed correctly most of the time;
3. help for structuring an answer is available before and during speaking, inside the chat;
4. coaching never delays or interrupts the conversation and is reviewed after it;
5. useful phrases come back later for spoken review.

**MVP acceptance:** the learner practises ≥ 10 minutes on five different days within two weeks using
only F1–F10 and reports that answers are easier to structure than in the first alpha.

## Delivery rules

- One feature = one commit: a user-visible vertical slice, testable by speaking into the app.
- `[x]` means accepted **in the built app on a physical Mac**. `bun run verify` covers contracts,
  state, persistence and browser flows; microphone, Whisper, TTS and perceived latency need the Mac.
- Measure before and after any latency or STT change; record the numbers in the commit body.
- Every element of the approved design is either built or listed here; nothing is dropped silently.

## MVP features

`[x]` accepted · `[~]` built, waiting for the physical-Mac check · `[ ]` not started

| ID | Feature | Status | Acceptance on the Mac |
| :--- | :--- | :---: | :--- |
| F1 | Streaming conversation providers | `[x]` | first token < 1 s median; no invalid replies in 20 turns |
| F2 | Warm microphone, hands-free turns | `[x]` | first word captured 10/10; listening starts < 200 ms; 10 min hands-free |
| F3 | Accurate speech recognition (`small.en`, warm `whisper-server`, glossary prompt, live transcript) | `[~]` | 30 own technical terms ≥ 90 %; 15 s answer transcribed < 1.5 s |
| F4 | Speak while generating + voice visual | `[~]` | end of speech → first AI audio < 2.5 s median over 10 turns; interruption works on speakers and headphones |
| F5 | One Talk screen with a quiet tip marker and the answer review on the wrap-up | `[~]` | 10 turns: feedback for every answer, reply never delayed by it |
| F6 | Answer planner (frame → phrases → example, prefetched) | `[~]` | help instant for ≥ 9 of 10 questions |
| F7 | Stuck rescue (next step, simpler, missing word) | `[~]` | a stuck moment resolved in < 10 s without leaving the chat |
| F8 | Topics, profile, time-based sessions | `[~]` | three sessions on different topics feel relevant |
| F9 | Session wrap-up | `[~]` | real session → phrases and notes make sense; save/undo; they return in review |
| F10 | Spoken phrase review + warm-up | `[~]` | six-item review, shadowing, Show phrase, warm-up choose/skip |
| F11 | Write, then speak | `[~]` | full write → review → speak → review run with real audio |
| F12 | Practice my usual mistakes | `[~]` | five relevant questions, real audio, resume (runs as a Talk conversation, #80; Mac check pending) |
| F13 | Translate a word or phrase | `[~]` | selection of a word or phrase (up to 8 words) in Talk/notes/Memory; visible trigger; readable panel; translation under 1 s warm; model download consent |
| M1 | Mistakes section: lessons by rule, four-step exercises, back-again by rule ([spec](PRODUCT_SPEC.md#9-mistakes)) | `[~]` | a week of real sessions: every mistake gets a lesson; a practice run of six steps in about five minutes; a broken rule comes back as due |
| V1 | Natural local voice (Supertonic 3, four voices, system fallback) — taken ahead of the avatar | `[~]` | sounds natural; first audio quick; busy or slow engine falls back without a gap |

The physical-Mac checks for F3–F13 and V1 run in one later pass.

## In progress

Work items live in GitHub issues (milestones *MVP* and *After MVP*).

## Designed, not built

Approved in the glass design canvas ([DESIGN](DESIGN.md)); each has a GitHub issue.

- **More top-right card offers** (#366, #371) — the boards also show "Remember the phrase" (the
  meaning as the cue, the phrase said inside a sentence) and "Fill the gap" (the typed fallback while
  the microphone is busy), and a pill "Another app took the mic — answer kept · Type it". The prompt
  rotation has no kind for the first two yet, and answer capture does not say when another app takes
  the microphone.
- **Level meter beside Done in check-ins** (#370, #371) — the boards put level bars beside Done
  while the learner answers in the panel or the card; answer capture reports no microphone level
  yet, so Done stands alone.
- **Talk details** (screen and turn loop, #74) — the canvas boards Main, TalkThinking, TalkError and
  TalkLight were not reachable while the screen was built, so it follows [DESIGN](DESIGN.md) and the
  tokens. Still to compare with the boards on the Mac: hands-free as a pill in the header (it is a
  switch in the flow strip under Eva), the chat fading over Eva's lower half, and the exact spacing
  of the stage.
- **Phrase of the hour in Talk** (#372) — the widget and the menu-bar panel share one phrase of
  the hour; Eva's hints in Talk do not use it yet, so each phrase is still met on fewer surfaces than
  the issue asks.

## Built after the MVP

- **Lesson of the day** (#284) — a card on the Start screen runs a standard lesson (30–45 minutes) or a long one (about an hour, remembered) at `/lesson`: Fix yesterday (up to six of the learner's own due or repeated mistakes, fixed with one try, checked locally and said aloud; #318), Phrases of the day (three to five phrases the learner needed, met on one card, then built, filled and used, checked locally and saved to Memory; #319), a one-minute plan with the phrases and a conversation with Eva where they are pinned and tick when said, with Eva's hint in her own reply when one fits (#320), its Debrief, Lock it in once the Debrief is ready, a short retell of the same topic and a one-screen result. The long lesson adds Listen before Talk (Eva's answer to today's question with the phrases of the day, written by Claude Code in the background and skipped when not ready; listen, catch the phrases in gaps, shadow sentence by sentence; #323) and Write for work with the phrases of the day after the retell. Every step can be skipped; skipping Talk leaves no Debrief or Lock it in; Finish later and Continue lesson resume at the same step. The retell is three rounds (2:00, 1:30, 1:00) while the speaking pace is below target and one round of 2:00 otherwise. Rust holds the lesson (one row a day in `lessons`) and its order; the conversation never waits for it. Open: checked by hand on the Mac (microphone, real Whisper, real coaching timing).
- **Interview packs** — a Mock interview tile under Other practice on the Start screen (HR, behavioural or technical). Rust builds a plan of six questions from a local bank (varied by day, role and stack filled in from the profile) and saves it with the session. Eva acts as the interviewer: one acknowledgement, at most one follow-up when an answer is thin, then the next planned question; Talk shows "Question 3 of 6"; after the last answer Eva closes and the usual wrap-up follows. Behavioural answers get a STAR check (missing Situation, Task, Action or Result) in the Debrief. Open: more questions per bank and packs for other roles.
- **Work role-plays** (#287) — a Work role-plays tile under Other practice on the Start screen with five packs: daily standup, explaining your architecture, pushing back on an estimate, an incident call and small talk at a conference. They reuse the interview plan: Rust holds four scripted lines of the other person, the situation and a goal of three points; Eva plays that person in character, follows up once on a thin answer, and closes with the pack's line. Talk shows the situation, the goal and "Step 2 of 4". Coaching marks which goal points each answer reached; the Debrief says whether the goal was reached and, for each missed point, the phrases that would have helped. Open: checked by hand on the Mac, packs for other roles.
- **Progress view** — a Progress entry in the sidebar with the last eight weeks from local data: mistakes per 100 words with the rule that eased and the one that keeps coming back (each with a real wording), saved words used on the learner's own, everyday-word rates, minutes spoken and answer length. Weeks without a conversation are gaps. The rule that eased shows a Before / After pair of the learner's own answers when a later correct one exists (a coached answer Eva steered toward the rule, else a spoken practice attempt), else the earliest wording with its more natural form. Open: nothing.
- **Shadow your own answer** (#289) — Shadow it on a Debrief answer card plays the better version with the local voice in chunks of three to eight words (split at punctuation and linking words); the learner repeats each chunk, local STT and Rust check the words (in order, tolerant of case, contractions and compound spellings as in Say it), Again or Next chunk, then a summary of words heard. Nothing is stored and raw audio is discarded. Open: checked by hand on the Mac (real voice, microphone, Whisper on short chunks).
- **Windows build** — an unsigned NSIS installer from the `windows-installer` workflow (Gemini,
  Claude Code native install, whisper on Vulkan with CPU fallback, natural voice as a download). Open: code signing.
- **4/3/2 retelling drill** — a Retell 4/3/2 tile on the Start screen opens `/retell`; three hands-free rounds of 4, 3 and 2 minutes on a local prompt (Another prompt or your own), a local result card (words per minute, long pauses per minute, fillers per 100 words, round 1 content kept in round 3) and an optional Review round 3 that opens its Debrief. Pauses come from the microphone level, since local Whisper returns no word timestamps. Prompts come from the learner's own data (short answers of the last 14 days, then the profile, then the fixed list) and show their source. Open: an Eva prompt from the conversation provider.
- **Write for work** — a Write for work tile under Other practice opens `/write-for-work`: pick Slack reply, PR review comment, incident update, email to a client or written standup, read a realistic situation filled from the role and stack in About you, type the message, and the Claude Code CLI (Sonnet) checks correctness, tone, concision and natural phrasing. The corrected message shows as a typed diff with a plain why for each fix, then Say it reads it back in parts from memory and a local check marks each word said or missing. Nothing is sent to Slack or GitHub and nothing is saved. Open: a history of written messages and effects on Mistakes and Memory.

- **Menu-bar check-ins** — Eva in the menu bar opens a panel with small talk (two minutes), today's construction (meaning, when, example, say one of your own; a sentence that uses it saves the phrase to Memory), a minute of self-talk with one or two fixes saved to Mistakes (#290), the first due phrase or mistake and the current focus rule. Opt-in nudges (every 1–3 hours, quiet hours, weekdays only, never over a full-screen app, Focus holds them, withdrawn after 20 minutes); off by default ([spec §9.7](PRODUCT_SPEC.md#97-check-ins-from-the-menu-bar)). A desktop widget shows the phrase of the hour, and a tap opens Say it for it (#282, #372; [architecture §3.2](ARCHITECTURE.md#32-desktop-widget)). Open: the crutch-phrase target once #279 lands, checked by hand on the Mac.
- **Words from other apps** — select a word anywhere, press ⌃⌥E (configurable) and a small panel shows its meaning, translation and an example made on the Mac; Save adds it to Memory for review, check-ins and Eva's questions. Opt-in with an explained Accessibility permission ([spec §9.7](PRODUCT_SPEC.md#97-check-ins-from-the-menu-bar), #283). Open: checked by hand on the Mac.
- **Back from earlier** (#390; [spec §9.6a](PRODUCT_SPEC.md#96a-lesson-of-the-day)) — before today's phrases, up to three earlier phrases of the day whose Memory review is due (oldest first, picked once a day) come back as their native-language Build sentence (the English meaning until it is translated) with "Say it in English". The learner speaks (live transcript, editable "What we heard"), types or picks Show me; the English sentence then shows with the phrase marked. A spoken answer is a Memory review (Remembered with the phrase, Need practice without); typed answers and Show me leave the card due. Open: Use tiles from the spec are not built; checked by hand on the Mac.
- **Say it in English** (#367; [spec §9.7](PRODUCT_SPEC.md#97-check-ins-from-the-menu-bar)) — a check-in kind in the menu-bar panel: a native-language sentence about the learner's work with a due phrase, a phrase of the day or an open Mistakes rule as the target. Claude Code (Sonnet) writes up to three sentences ahead in one background call from About you and keeps them in `say_it_prompts` (migration 49) for the day, so the next one shows at once; the learner says or types the English, and a check says whether the target was used in a grammatical sentence that keeps the meaning, with a natural version and, on a miss, one short why. A spoken phrase answer moves the card's review as in Memory; typed answers and rules leave the schedule alone, and the learner's sentence is not stored. Open: the proactive card (#366) reuses the same commands; the panel row is always shown and says what is missing instead of hiding; latency measured by hand on the Mac.
- **Memory as the dictionary** (#392; [spec §8.2](PRODUCT_SPEC.md#82-the-dictionary)) — Memory, subtitled "Your dictionary", lists every saved phrase grouped by day, newest first, under headers like "Yesterday · Lesson · 3 phrases of the day"; Due first sorts by next review instead. Each row shows the translation into the native language and a chip per source (Phrase of the day, Debrief, Other app, Check-in). Filter chips All, Phrases of the day, Saved by me and Due today; search also matches the meaning and the translation. An opened entry shows the meaning, translation, kind, review status, where it was met, the In conversations list, Say it now, Archive and Delete. Translations filled in the background arrive through the `memory-translated` event. Open (in the canvas, not built): two examples with Hear it, the pattern, Open the lesson and Open its Debrief links, and search over a phrase's forms — a card keeps none of them yet; checked by hand on the Mac.

## After the MVP

Ordered by expected value; start only with real usage data.

1. **Avatar** — 2D Eva animated by real audio, later 3D with lip-sync driven by the natural voice's
   PCM; experimental own character (Rive/Lottie, ten states, fallback to Eva) in Settings › Eva.
2. **Eva grows further** — a **garden** where a plant in full bloom moves and Eva starts a new
   seed, **unlockable** leaf and bloom colours, leaves that **light up** at the moment of sunshine,
   and drops from quick questions asked in the menu bar.
3. **Pronunciation** — phoneme-level scoring as a separate pipeline (word-level shadowing is built: Eva's example, #323, and Shadow it in the Debrief, #289).
4. **"Rephrased" evidence** — a Memory tag for when the learner avoided the target wording on
   purpose. It needs a new outcome from the usage review, so it follows the With help tag.

## Decisions

| Topic | Decision |
| :--- | :--- |
| Practice language | Practice content is English only. Three exceptions: on-demand translation of a selected word or short phrase into the native language (F13), on device; a one-line calque note naming the native-language phrase a calque copies, shown under the why only when the native language is set (owner approved 2026-12-06); and the native-language prompt sentence of Build and Back from earlier in Phrases of the day, of Say it in English in the check-in panel (#367), and the translation shown in the dictionary (#374, #378), only when the native language is set — the answer is always English. Russian is the default native language. |
| Conversation provider | Gemini API (default, free tier) and Apple Foundation Models (on-device fallback), both streaming behind one trait. Default chosen by measured time to first spoken word. |
| Background AI | Coaching (batches of ≤ 5 answers), wrap-up, review material and rescue run through the Claude Code CLI (`claude`) on Sonnet; legacy `agy` only when Claude Code is missing. The Gemini API free quota is reserved for conversation and the F6 planner. Background AI never runs on the real-time path. |
| Speech | Local Whisper (`small.en` when installed). Local natural voice (Supertonic 3) with macOS system voices as fallback. |
| Gemini key | Pasted in Settings, encrypted file bound to this Mac (no Keychain prompt); `ENG_TRAINER_GEMINI_API_KEY` for development. Free-tier data use is stated next to the field. |
| Usage-review / mastery streak | Frozen: kept working, not extended. Exception: it runs after the session on answers 1, 2 and those after a steered question (TR §9.2). |
| Portability | macOS is the shipped target. The Rust core builds and tests on Windows (CI); Apple helpers report unavailable there. Core code keeps providers behind traits and no macOS APIs outside adapters. |
| Not planned | Streaks, guilt mechanics, badges, five-dimension benchmark, separate Interview/Drills/Progress modes before the MVP. |
