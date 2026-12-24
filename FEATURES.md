# Features

What is built, grouped by where the learner meets it. Each row links to the `flow.md` that shows how
the feature works as a sequence diagram. IDs and acceptance status are in [ROADMAP](docs/ROADMAP.md);
behaviour is specified in [PRODUCT_SPEC](docs/PRODUCT_SPEC.md).

Code layers: a **screen** composes **features**; features share state through **core** modules and
never import each other ([FRONTEND](docs/engineering/FRONTEND.md)).

## Map

Everything the learner can use, by screen:

```mermaid
mindmap
  root((English Trainer))
    Start
      Practice setup
      Greeting by name
      Lesson of the day
      Warm-up line
      Lock it in pill
      Other practice
      Write for work
      Last conversation
      Continue
    Talk
      Streaming conversation
      Answer capture
      Need help?
      Stuck
      Quiet tip marker
      Spoken recall
      Write, then speak
      Translate a selection
    Wrap-up
      Session summary
      Debrief
      Shadow it
    Mistakes
      Lessons by rule
      Practice run
      Say it better
      Rehearse
    Progress
      Eight weeks
      Speaking activity
      Last 30 days in the sidebar
    Menu bar
      Check-in panel
      Nudges
      Words from other apps
    Memory
      Practice cards
      Spoken review
      Library
    Eva growth
      Growth card and screen
      Look and Dock icon
    Settings
      Conversation AI and key
      Microphone and speech
      Voice
      About you
      Translation
      Appearance and privacy
    First run
      Microphone
      AI provider
      Voice
```

How the screens connect in the learning loop:

```mermaid
flowchart LR
  first["First run<br/>microphone · AI · voice"] --> start["Start<br/>mode · topic · length"]
  start -->|"Speak · Text chat<br/>Write, then speak"| talk["Talk<br/>help · Stuck · translate"]
  talk -->|"Finish"| wrap["Wrap-up<br/>review of every answer"]
  wrap -->|"saved phrases<br/>and mistakes"| memory["Memory<br/>library"]
  memory -->|"due today"| review["Spoken review<br/>warm-up"]
  review --> talk
  memory -->|"usual mistakes"| talk
  talk -.->|"minutes spoken"| growth["Eva grows<br/>Dock icon"]
```

## Start

The first screen: one Talk to Eva button with a remembered choice (Change opens how, topic and length), a quiet warm-up and Lock it in line, and the other practice below.
Screen: [`screens/talk-start`](apps/desktop/src/screens/talk-start/flow.md).

| Feature | ID | What it does | Flow |
| :--- | :---: | :--- | :--- |
| Practice setup | F8 | The Talk to Eva button and, under Change, Speak, Text chat or Write, then speak; a topic; a suggested length or No limit; the choice is remembered | [practice-setup](apps/desktop/src/features/practice-setup/flow.md) |
| Greeting by name | F8 | "Good afternoon, Alex" from the saved profile | [personal-profile](apps/desktop/src/features/personal-profile/flow.md) |
| Warm-up line | F10 | One switch line to start with a spoken warm-up on the due phrases, or skip it | [review-warmup](apps/desktop/src/features/review-warmup/flow.md) |
| Lesson of the day | — | One button runs Fix yesterday on the learner's own due mistakes, Phrases of the day (due phrases of earlier days back first, then meet, build, fill, use), a conversation, its Debrief, Lock it in and a short retell of the same topic, then a one-screen result; every step can be skipped and Finish later resumes at the same step | [lesson-of-the-day](apps/desktop/src/features/lesson-of-the-day/flow.md) |
| Retell 4/3/2 (Other practice tile) | — | One story told in 4, 3 and 2 minutes, with a local result card of pace, pauses, fillers and kept content | [retell-drill](apps/desktop/src/features/retell-drill/flow.md) |
| Write for work (Other practice tile) | — | Write a Slack reply, PR comment, incident update, client email or standup for a realistic situation, get feedback on correctness, tone, concision and phrasing with the corrected diff and why, then say the better message aloud in parts | [work-writing](apps/desktop/src/features/work-writing/flow.md) |
| Mock interview (Other practice tile) | — | HR, behavioural or technical interview of six planned questions with at most one follow-up each, "Question N of 6", a closing line, and a STAR check on behavioural answers | [mock-interview](apps/desktop/src/features/mock-interview/flow.md) |
| Work role-plays (Other practice tile) | — | Five work situations (standup, architecture, estimate pushback, incident call, conference small talk) with Eva in character, a goal of three points, "Step N of 4", and a goal check with helpful phrases in the Debrief | [role-play](apps/desktop/src/features/role-play/flow.md) |
| Last conversation and Lock it in pill | F9 | One line naming the latest finished conversation with Open its Debrief and See all (a list of all of them; a row reopens its wrap-up and Debrief, [`screens/conversations`](apps/desktop/src/screens/conversations/flow.md)), and a pill when its mistakes are not locked in yet | [conversation-history](apps/desktop/src/features/conversation-history/flow.md) |
| Continue | — | Resumes a conversation that is still open, also after a restart | [session-resume](apps/desktop/src/features/session-resume/flow.md) |

## Talk

The conversation itself. Screen: [`screens/talk`](apps/desktop/src/screens/talk/flow.md).

| Feature | ID | What it does | Flow |
| :--- | :---: | :--- | :--- |
| Streaming conversation | F1, F4 | Eva's reply streams in and is spoken sentence by sentence; the learner can interrupt | [practice-turn](apps/desktop/src/core/practice-turn/flow.md) · [talk-dialogue](apps/desktop/src/features/talk-dialogue/flow.md) |
| Call with Eva | — | The voice talk as a full-window call: Eva large, captions of the last three messages, Mute, Captions, End call, and a soft correction inside her reply | [screen](apps/desktop/src/screens/talk/flow.md) · [talk-composer](apps/desktop/src/features/talk-composer/flow.md) · [talk-dialogue](apps/desktop/src/features/talk-dialogue/flow.md) |
| Type a word | — | Type a forgotten word in your own language; Eva says it in English and the question stays open | [word-help](apps/desktop/src/features/word-help/flow.md) |
| Answer capture | F2, F3 | Warm microphone, push-to-talk or hands-free, turn detection, live transcript | [answer-capture](apps/desktop/src/core/answer-capture/flow.md) · [talk-composer](apps/desktop/src/features/talk-composer/flow.md) |
| Session header and clock | F8 | Progress, the session clock and Finish | [talk-session](apps/desktop/src/features/talk-session/flow.md) |
| Planning pause | F6 | Opt-in 20 second pause after Eva's reply with the four-step answer frame and Speak now | [planning-pause](apps/desktop/src/features/planning-pause/flow.md) |
| Need help? | F6 | Frame, Phrases and a model Example, prepared before the learner starts | [answer-help](apps/desktop/src/features/answer-help/flow.md) |
| Stuck | F7 | Next step, a simpler way to say it or a missing word, without ending the recording | [rescue](apps/desktop/src/features/rescue/flow.md) |
| Quiet tip marker | F5 | An answer with a review waiting gets a marker; the review itself is on the wrap-up | [talk-dialogue](apps/desktop/src/features/talk-dialogue/flow.md) |
| Spoken recall | — | After the last answer, say a phrase saved in an earlier session | [spoken-recall](apps/desktop/src/features/spoken-recall/flow.md) |
| Write, then speak | F11 | Write an answer, see it reviewed, then say it aloud and see that reviewed | [write-speak](apps/desktop/src/features/write-speak/flow.md) |
| Translate a selection | F13 | A selected word or phrase in the learner's language plus an English explanation, on the Mac | [text-translation](apps/desktop/src/features/text-translation/flow.md) |

## Wrap-up

The page after Finish. Screen: [`screens/wrap-up`](apps/desktop/src/screens/wrap-up/flow.md).

| Feature | ID | What it does | Flow |
| :--- | :---: | :--- | :--- |
| Session summary | F9 | Numbers, the still-checking line and Take for the words of the Debrief, with undo | [wrap-up](apps/desktop/src/features/wrap-up/flow.md) |
| Debrief | F5 | One card per answer: your own sentence to fix first when it holds an open mistake (wrong part marked, a hint, Check, Say it, Show me), then the better version with changed words marked, why, Fix / Better / Missing word, up to five words to take per session, Hear it and Say it again; the summary offers Lock it in and shows the Phrase of the week, a recurring crutch phrase or calque with its trend, replacements and your own sentence, the Linking word of the week with its count and an example, and the Shape of one answer: point, reason, example and wrap-up rated, then the same answer reshaped | [coaching-note](apps/desktop/src/features/coaching-note/flow.md) |
| Shadow it | F5 | On a Debrief answer card: the better version played by the local voice in chunks of three to eight words, the learner repeats each one and the words heard are marked, then a short summary; also in the lesson's Debrief | [shadow-answer](apps/desktop/src/features/shadow-answer/flow.md) |

## Mistakes

Recurring mistakes grouped by rule, with lessons and practice. Screens:
[`screens/mistakes`](apps/desktop/src/screens/mistakes/flow.md), [`screens/mistake-run`](apps/desktop/src/screens/mistake-run/flow.md),
[`screens/say-better`](apps/desktop/src/screens/say-better/flow.md).

| Feature | ID | What it does | Flow |
| :--- | :---: | :--- | :--- |
| Mistake library | M1 | Rule groups, the mistake card with its lesson, and the rule card | [mistake-library](apps/desktop/src/features/mistake-library/flow.md) |
| Practice run | M1 | Up to six exercises, one per mistake, planned and checked in Rust | [mistake-run](apps/desktop/src/features/mistake-run/flow.md) |
| Lock it in | F5 | After the Debrief, five rounds (Fix it, Choose, Fill the gap, Write it, Say it) on the conversation's main mistakes; Fix it shows your own sentence with the wrong part marked and a hint before the answer (the Debrief card does the same first), with a cheat sheet and a summary; screen [`screens/lock-in`](apps/desktop/src/screens/lock-in/flow.md) | [mistake-run](apps/desktop/src/features/mistake-run/flow.md) |
| Say it better | — | Earlier answers said again from memory, then compared with the version to keep | [say-better](apps/desktop/src/features/say-better/flow.md) |
| Rehearse | F5 | Phrases from the Debrief drilled one at a time in new contexts: Learn it, Fill it in, Say it; a miss comes back once at the end; after Lock it in or from the Start screen; the lesson's Phrases of the day run lives here too; screen [`screens/rehearse`](apps/desktop/src/screens/rehearse/flow.md) | [phrase-drill](apps/desktop/src/features/phrase-drill/flow.md) |

## Progress

The last eight weeks compared, counted in Rust from local sessions. Screen:
[`screens/progress`](apps/desktop/src/screens/progress/flow.md).

| Feature | ID | What it does | Flow |
| :--- | :---: | :--- | :--- |
| Progress | — | Mistakes per 100 words, the rule that eased and the one that keeps coming back, saved words used, phrases you lean on, minutes spoken | [progress](apps/desktop/src/features/progress/flow.md) |
| Speaking activity | — | A 26-week grid of the days spoken on Progress, and the "Last 30 days" block in the sidebar (10 × 3 days, this week's minutes, mistake rate, own words), from local sessions only | [speaking-activity](apps/desktop/src/features/speaking-activity/flow.md) |

## Menu bar

Eva in the menu bar opens a small panel for short check-ins during the day. It is a second window
that loads the same app with `?window=check-in`. Screen: [`screens/check-in-panel`](apps/desktop/src/screens/check-in-panel/flow.md).

| Feature | ID | What it does | Flow |
| :--- | :---: | :--- | :--- |
| Desktop widget | — | macOS widget with the phrase of the hour; one tap opens Say it for that phrase; reads a snapshot the app writes | [architecture §3.2](docs/ARCHITECTURE.md#32-desktop-widget) |
| Words from other apps | — | A shortcut in any app opens a small panel next to the pointer with the selected words' meaning, translation and an example; Save adds them to Memory. A third window, `?window=word-capture` | [word-capture-panel](apps/desktop/src/features/word-capture-panel/flow.md) · [core](apps/desktop/src/core/word-capture/flow.md) |
| Check-in panel | — | One list of small talk (about two minutes with Eva), today's construction (say a sentence of your own), a native-language sentence about your work to say in English with a phrase or rule, a minute of self-talk with one or two fixes saved to Mistakes, the first due phrase or mistake, and your focus rule; every result counts in Memory and Progress | [check-in-panel](apps/desktop/src/features/check-in-panel/flow.md) · [core](apps/desktop/src/core/check-in/flow.md) |

## Memory

Saved phrases and recurring mistakes. Screens: [`screens/memory`](apps/desktop/src/screens/memory/flow.md),
[`screens/spoken-review`](apps/desktop/src/screens/spoken-review/flow.md).

| Feature | ID | What it does | Flow |
| :--- | :---: | :--- | :--- |
| Practice cards | F10, F12 | Start the spoken review or the usual-mistakes practice | [memory-practice](apps/desktop/src/features/memory-practice/flow.md) |
| Spoken review | F10 | A situation per due item, the answer aloud, Rust decides whether the wording came up | [spoken-review](apps/desktop/src/features/spoken-review/flow.md) |
| Library | — | The dictionary: phrases grouped by day with the lesson of that day or sorted by next review, translation and source chips, filters (Phrases of the day, Saved by me, Due today), search over meaning and translation, evidence (Say it now, With help), archive and delete | [memory-library](apps/desktop/src/features/memory-library/flow.md) |
| Learning data | — | Reads and decodes Memory from Rust for every feature above | [learning-memory](apps/desktop/src/core/learning-memory/flow.md) |

## Eva growth

Eva grows from a seed to full bloom with every minute spoken; nothing wilts and there are no streaks.
Screen: [`screens/growth`](apps/desktop/src/screens/growth/flow.md).

| Feature | ID | What it does | Flow |
| :--- | :---: | :--- | :--- |
| Growth card and screen | — | The sidebar card, the stage strip, "How Eva grows" and "Today" | [eva-growth](apps/desktop/src/features/eva-growth/flow.md) · [core](apps/desktop/src/core/eva-growth/flow.md) |
| Eva's look and Dock icon | — | Colours, motion, show growth, a Dock icon that grows with her | [eva-settings](apps/desktop/src/features/eva-settings/flow.md) · [eva-look](apps/desktop/src/core/eva-look/flow.md) |

## Settings

Screen: [`screens/settings`](apps/desktop/src/screens/settings/flow.md).

| Feature | ID | What it does | Flow |
| :--- | :---: | :--- | :--- |
| Conversation AI | F1 | Provider, Eva's style, Test AI response | [ai-provider](apps/desktop/src/features/ai-provider/flow.md) · [ai-settings](apps/desktop/src/core/ai-settings/flow.md) |
| Gemini key | F1 | The key goes to an encrypted file; only its status comes back | [gemini-key](apps/desktop/src/features/gemini-key/flow.md) |
| Usage | — | Requests counted and limit errors noted for Gemini and `agy` | [api-usage](apps/desktop/src/features/api-usage/flow.md) |
| Words from other apps | — | Opt-in switch, the shortcut and Accessibility access; off by default | [word-capture-settings](apps/desktop/src/features/word-capture-settings/flow.md) · [core](apps/desktop/src/core/word-capture/flow.md) |
| Check-ins | — | Opt-in nudges: how often, quiet hours, weekdays only; off by default | [check-in-settings](apps/desktop/src/features/check-in-settings/flow.md) · [core](apps/desktop/src/core/check-in/flow.md) |
| Conversation flow | F2 | Hands-free, listening after Eva, interrupting by voice, end-of-turn pause, planning pause, auto-send | [conversation-flow-settings](apps/desktop/src/features/conversation-flow-settings/flow.md) · [core](apps/desktop/src/core/conversation-flow/flow.md) |
| Microphone | F2 | Input device, live level, ten-second check | [microphone-settings](apps/desktop/src/features/microphone-settings/flow.md) · [audio](apps/desktop/src/core/audio/flow.md) |
| Speech recognition | F3 | Whisper model, a speech check on the learner's own voice, live transcript | [speech-recognition-settings](apps/desktop/src/features/speech-recognition-settings/flow.md) |
| Personal glossary | F3 | Words and names Whisper should know | [glossary](apps/desktop/src/features/glossary/flow.md) |
| Voice | V1 | Natural local voices or system voices, speed, a sample | [voice-settings](apps/desktop/src/features/voice-settings/flow.md) · [voice-preference](apps/desktop/src/core/voice-preference/flow.md) · [speech](apps/desktop/src/core/speech/flow.md) |
| About you | F8 | Name, role, stack, interests and goals for Eva's prompts | [personal-profile](apps/desktop/src/features/personal-profile/flow.md) |
| Translation | F13 | Native language and preparing the language pair | [translation-settings](apps/desktop/src/features/translation-settings/flow.md) · [core](apps/desktop/src/core/translation-settings/flow.md) |
| Appearance | — | System, Light or Dark | [appearance](apps/desktop/src/features/appearance/flow.md) |
| Permissions | — | What macOS may ask for, its state and why; macOS only | [system-permissions](apps/desktop/src/features/system-permissions/flow.md) |
| Privacy | — | What stays on the Mac, keeping raw audio, deleting recordings | [privacy](apps/desktop/src/features/privacy/flow.md) |
| Setup details | — | What the app found for Whisper, `claude` and the database; run setup again | [setup-details](apps/desktop/src/features/setup-details/flow.md) |

## First run

Three steps on the first launch: microphone, AI provider with the Gemini key, and Eva's voice.
Screen: [`screens/first-run`](apps/desktop/src/screens/first-run/flow.md) · rules: [first-run](apps/desktop/src/core/first-run/flow.md).

## Shared core

| Module | What it owns | Flow |
| :--- | :--- | :--- |
| Practice session | The open conversation, its stage and the Rust boundary | [practice-session](apps/desktop/src/core/practice-session/flow.md) |
| External link | Opening links in the browser | [external-link](apps/desktop/src/core/external-link/flow.md) |
