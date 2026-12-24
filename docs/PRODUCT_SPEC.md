# Product specification

What the app is for and how it should behave. Status in [ROADMAP](ROADMAP.md), look in
[DESIGN](DESIGN.md), contracts in [TECHNICAL_REQUIREMENTS](TECHNICAL_REQUIREMENTS.md).

## 1. Vision

A macOS desktop app for spoken English practice: a voice conversation with an AI partner that
answers quickly, helps the learner build an answer while speaking, and turns each session into a
few remembered phrases.

> The learner starts answering in English before composing the whole answer in another language.

## 2. User and problem

- A non-native speaker who reads and listens to English without difficulty; written English is
  stronger than speech.
- Speaking is barely trained. The learner knows *what* to say but struggles to connect ideas into
  a structured spoken answer in real time.
- Typical blockers: long pause before answering, translating from the native language, a missing
  word in the middle of a sentence, weak connectors, repeating the same sentence patterns, technical
  vocabulary that is known passively but not produced.
- Works in software; work and technical topics matter, and job interviews are a specialisation.

The level is treated as a trend (roughly B1 → B2), never as a certified CEFR result.

## 3. Core loop

```text
AI asks → plan (optional help) → speak → AI replies quickly
        → speak again, the conversation moves on without notes
        → after the conversation: a review of every answer, with a way to say it again
        → lock in its main mistakes → rehearse the better answers (optional)
        → keep useful phrases → mistakes and phrases return in later sessions
```

Principles:

1. **Speaking time first.** The learner should speak more than read.
2. **The conversation never interrupts itself for coaching.** In a live talk the learner moves
   forward and does not scroll back, so Talk shows only a quiet marker per answer; the full review
   waits on the wrap-up screen.
3. **One useful correction beats ten.** At most one focus point per answer, plus a natural
   rephrasing.
4. **Help is graduated and fades.** Frame → phrases → full example; cued answers are marked so they
   do not count as independent evidence.
5. **English only in practice.** The learner never needs to switch language to get help. One
   approved exception: on demand, a selected word or short phrase can be translated into the native language chosen
   in Settings, on this Mac (F13). Conversation, help, coaching and review stay in English.
6. **Evidence, not scores.** Progress is shown as concrete examples and simple local numbers.
7. **Privacy by default.** Speech is transcribed locally and raw audio is discarded unless the learner turns on "Keep raw audio" (local, deletable). The speech check recordings the learner makes are kept locally until deleted.

## 4. Talk screen (main experience)

A voice talk (Speak, including the talk of a lesson) is a call with Eva. Mistake practice, mock
interviews, role-plays, Text chat and Write, then speak use the workspace layout described below.

- **Call:** the sidebar is hidden while the call is on screen. Topic and time on top, Eva large in
  the middle with one status line, captions of the last three messages, and Mute, Captions, Type a
  word and End call below. Full history and coaching markers wait for the wrap-up; a chip counts
  the answers with something noted.
- **Soft correction, inside the call only:** when an answer has one clear mistake, Eva's reply says
  it correctly, marks the fixed words in the caption and asks to say it once more. Never twice in a
  row, only with Gemini, and it saves nothing. Every other mistake waits for the Debrief (§7).
- **Type a word:** the learner types a word or short phrase in their own language; Eva says it in
  English and the same question stays open. It takes no turn and is not coached. Eva waits while
  the field is open. There is no asking aloud: recognition hears English only.
- When the on-device backup answered, the call says "On this Mac".

In the workspace layout:

- **Top:** topic and current question; Eva shows listening, thinking and speaking states. Her
  listening visual follows actual microphone level; system speech events drive the speaking state.
- Eva starts speaking completed sentences while the rest of her reply arrives. Mic/Space and Esc
  interrupt her; "Speak anyway" also cancels a pending reply. Voice interruption is an optional
  Conversation flow setting, available only when the microphone confirms echo cancellation.
  Auto-listening waits until the whole reply has finished speaking.
- **Middle:** the dialogue. A learner message carries a quiet marker beside its input label: nothing
  while the answer is checked or when checking failed, "N tip(s)" or "Looks good" once it is ready.
  The marker is not a control and never changes the height of the message; the review is read on
  the wrap-up screen (§7).
- **Bottom:** voice-first composer. Push-to-talk or hands-free mode (end of turn after a
  configurable pause; "hold, I'm thinking" keeps the turn open). The recognised text can be
  corrected before it is sent; typing is possible but recorded as typed input.
- **Above the composer:** help for the current question (see §5).
- The AI reply starts playing while it is still being generated. Speaking or pressing record
  interrupts it.

Sessions are time-based (suggested 5, 10 or 15 minutes, default 10, or No limit; never enforced)
and can be finished at any moment. Closing the app keeps the session resumable.

### 4.1 Write, then speak

The Start screen also offers Text chat and Write, then speak on the same topics (under Change, §4.3). Text chat is
standalone social practice. Writing does not open the microphone or automatically play Eva's replies.

Write, then speak has four saved stages: write a conversation, review and repeat the written
corrections, answer the original questions aloud, then review the spoken corrections alongside the
written ones. “Ready to speak” starts the spoken rehearsal. Corrections stay asynchronous and their
pending or unavailable state remains visible. The learner can finish early or resume a saved stage.
Repeating the questions is cued practice; it does not establish independent mastery. Recurring
mistakes continue into the existing spoken Memory review.

### 4.2 Translate a word

On demand, the learner can select an English word or short phrase anywhere on a learning screen
(Talk, Lesson of the day, Debrief, Lock it in, Mistakes, Memory, Progress; not Settings or the first
run) and request its translation into the native language chosen in Settings (ROADMAP › Decisions has the default).
The original text stays in English. Selecting another word while a translation is open
translates the new word at once and replaces the open one. A keyboard word field offers the same lookup. Translation
runs through macOS Translation; a short English explanation uses local Apple Intelligence.
If the explanation is unavailable, the translation remains visible with a recovery message.
Looking up a word never pauses speech or waits in the conversation reply queue. Missing language
models are prepared only after an explicit action and macOS download consent.

### 4.3 The Start screen

One obvious action. Eva sits big and centred on top with the greeting ("Good afternoon, Anna") and
"Eva is ready when you are." Under her, a round accent mic button labelled **Talk to Eva** starts a
conversation at once with the remembered choice. Its ring pulses softly and stops under reduced
motion. A single line sums the choice up ("Speak · Work & technology · 10 min") next to a text
button **Change**; Change opens a panel with three labelled rows of chips (How: Speak, Text chat,
Write, then speak; Topic, with the free-topic field; Length) and **Random topic**, and reads **Done**
while open. The choice is kept between visits. For Text chat and Write, then speak the button's label
becomes Chat with Eva and Write to Eva.

Quiet extras sit under the summary and never compete with the button:

- **Warm-up:** when a phrase is due and the mode is Speak, one switch line ("Warm up with 2 due
  phrases first") puts the spoken review before the conversation (§8);
- **Lock it in:** when the latest finished conversation still has open mistakes, one pill says "3
  mistakes from yesterday are not locked in yet · 3 min" and opens Lock it in (§7.1). There is no
  streak and no copy about what was missed.

**Other practice · not a conversation** is a row of tiles, each with an icon, one line and Open →:
Retell 4/3/2 (§9.6), Write for work (§9.8), Rehearse (only while there are phrases to drill, §7.2), Mock interview (HR,
Behavioural or Technical buttons start it) and Work role-plays (Standup, Architecture, Estimate,
Incident and Small talk buttons start it). Last, one line names the latest conversation ("Last:
today · Daily life · Open its Debrief") with **See all**.

While a conversation is open, the Continue card replaces the mic button, the summary and Change, and
the Other practice tiles are hidden. Progress is not on this screen: the sidebar block below shows
it everywhere, and the speaking-activity grid is on the Progress screen.

**The sidebar's "Last 30 days" block** sits above the microphone status on every screen, under Eva's
growth card, with **Progress →** that opens Progress. It holds a 10 × 3 grid of days (darker = more
minutes spoken, no labels) and three lines: "Spoken this week · 42 min", "Mistakes per 100 words ·
6.1 → 4.3" (the earliest and the latest week of Progress, green when it fell) and "Words used on
your own · 7" (saved words said in the last four weeks). It has no streak counter and no guilt copy.
It hides in a short window (under 760 px high) and in the narrow icon rail.

Starting never waits for the screen: the start column fades and moves down (about 350 ms) while the
session is requested, Eva keeps her place, and on Talk the session line, Eva's first message, the
help chips and the composer drop in one after another (about one second). Reduced motion gets a plain
fade.

## 5. Help with structuring an answer

Help is prepared in the background as soon as a question appears, so it opens instantly.

| Level | Content |
| :--- | :--- |
| Frame | Three steps that fit the question type: point → reason → example; past → present → future; situation → action → result; compare → choose → justify. |
| Phrases | Three to five useful connectors and phrases for this exact question. |
| Example | A short complete model answer with replaceable details, which can be played aloud and then hidden before speaking. |

Additional tools:

- **Planning timer:** optional 15–30 s to think, with the frame visible.
- **Planning pause:** an opt-in Conversation flow setting. When Eva's reply has ended, Talk shows
  Plan your answer with a 20 s countdown and the four-step frame (Point, Reason, Example, Wrap-up)
  and keeps the microphone closed. The pause ends when the time is up or at Speak now, and then the
  microphone opens as listening after Eva does. Starting to record or sending an answer ends it
  at once. It never delays Eva's reply.
- **Stuck rescue:** during an answer, uses what was said so far to suggest the next connector,
  a sentence start, or a simpler way to express the idea.
- **Missing word:** describe the word in English and choose from suggestions.

Stuck appears during recording and also opens with S. Next step and Say it simpler use a local
snapshot of the newest speech; Missing word works from the typed English description alone.
Recording continues while help is prepared, Stop and Cancel remain available, and choosing a
candidate never changes or sends the answer. Continue speaking closes help and restores any prior
hands-free hold. Suggestions stay silent while the microphone is open.

Opening a help level is recorded as a cue before the content appears; background preparation is
not a cue. A cued answer remains available for coaching but cannot count as independent spoken
memory evidence. Planning expiry never starts recording; the learner chooses when to speak.

## 6. Topics and personalisation

- Topic groups: work and technology, daily life, opinions and debates, plans and stories, job
  interview (HR, behavioural, technical), free topic.
- Mock interview: from the Start screen the learner picks HR, behavioural or technical. The app
  holds a plan of six questions for that kind (a local bank, varied by day, with role and stack from
  the profile) and decides each turn: after an answer, one follow-up if the answer is thin and none
  was asked yet, otherwise the next planned question. Eva acts as a neutral interviewer (one short
  acknowledgement, one question, no coaching). Talk shows "Question 3 of 6"; after the sixth answer
  Eva closes the interview and the usual wrap-up follows. For behavioural answers the Debrief also
  names the missing STAR parts (Situation, Task, Action, Result).
- Work role-plays: the same plan engine with a real work situation and a goal. Packs: daily standup,
  explaining your architecture, pushing back on an estimate, an incident call and small talk at a
  conference. Each pack has the person Eva plays, the situation (with facts the learner needs, for
  example "the API is not ready"), a goal of three points and four lines of the other person. Eva
  stays in character, follows up once on a thin answer and closes with the pack's line. Talk shows the
  situation, the goal and "Step 2 of 4". Coaching marks the goal points each answer reached; the
  Debrief opens with the goal: reached, not reached (each missed point with two phrases that would
  have helped) or still being checked while coaching runs. Group conversations are out of scope.
- The AI varies question types: describe, explain, compare, give an opinion, tell a story,
  disagree politely, explain a technical idea simply, react to an unexpected follow-up.
- A short profile (role, stack, interests, goals) makes questions relevant and feeds the speech
  recognition glossary. An optional name (at most 40 characters) is used only in the Start greeting
  ("Good morning, Oleksii"); it stays on the Mac and is not sent to AI providers.
- The AI partner speaks natural everyday English and never invents facts about the learner. By
  default (Settings > Conversation AI > Eva's style: Natural) a reply is two to four sentences with
  a varied reaction (agreeing, relating, light humour, a short opinion of her own) and one question;
  "Short and simple" keeps one or two short sentences plus a question.

## 7. Session wrap-up

At the end of a session:

- local numbers for the session: speaking time, words per minute, average answer length;
- **Debrief:** one card per answer, one at a time, with a "3 / 8" progress and Back / Next. A card
  shows Eva's question, what was said, a better version with the changed words marked and one short
  reason. The better version is one step above the learner's level (B1 to B2): natural spoken
  English usable tomorrow at work, not native polish and not rare or literary words. The answer's
  findings are grouped as **Fix** (an error, at most two), **Better** (a correct but plain fragment
  and a stronger version that teaches a word, collocation or phrase the learner did not use; a tense
  fix is a Fix, never a Better; at most two) and **Missing word** (a fragment where the learner
  searched for a word, shown by fillers, roundabout phrasing or repeated very, thing, do, good,
  make: the exact word or phrase and a short plain-English meaning; at most two). Each card offers
  one or two **words to take**, each with its meaning and an example from the better version.
  Actions: **Hear it**, **Say it again** (record, transcribe locally, compare with the first try;
  days later the same comparison runs in **Say it better**, §9.5), **Shadow it** and **Take** per word.
  **Shadow it** plays the better version with the local voice in chunks of three to eight words (split at
  punctuation and before linking words such as and, but, because, which; a fragment under three words joins a
  neighbour). The learner repeats each chunk (transcribed locally); the words heard and missed are marked, with
  **Hear it**, **Slower**, **Again**, **Skip** and **Next chunk**. The check is word-level and lenient like Say it:
  order matters, case, punctuation, contractions and compound spellings do not. A short summary ends the run (chunks
  shadowed, words heard, each chunk with its misses) with **Shadow again** and **Close**. Nothing is stored.
  **Fix it yourself first:** when the answer holds a stored mistake that is still open, the card
  opens with the learner's own sentence, the wrong words highlighted and the rest of the sentence
  dimmed, and a one-line hint of the kind of problem (tense, word order, preposition, article,
  agreement, verb form, word form, collocation, word choice) that never gives the answer. A field
  holds the said fragment. The learner types a fix and presses **Check**, says it with **Say it**
  (transcribed locally, checked as spoken), or presses the quiet **Show me**. The fix check of §9.3
  reads it, so a small slip beside the fixed mistake or a different wording says so. Only then the
  outcome shows on top: "You fixed it yourself.", "Not quite — here is the version to keep." (a
  typed miss first shows "You wrote:" with the wrong and missing words marked, then "Keep:") or
  "Here is the version to keep.", the version to keep with the changed words marked, the
  explanation and the Use / Not pair; the usual card (better version, findings, words to take, Say
  it again) follows below it and stays hidden until then. The first answer is final and is checked
  on this Mac, with no AI call. A correct first answer moves the mistake one step up the Mistakes
  ladder (§9.3), says "Counts as a stronger pass · moves to step N of 4 in Mistakes", and a miss or
  Show me changes nothing. Without a stored mistake the card works as before. After the
  last card a short summary lists the words taken and, once two
  conversations have been saved, **Your habits**: up to three plain words the learner says again
  and again, each with its trend, for example "very 3.4 → 1.2 per 100 words" (the rate in the
  earliest and the latest of the last five conversations). The wording is calm and judges nothing;
- **Habits:** counted locally from the learner's own answers, without AI (rules in
  TECHNICAL_REQUIREMENTS §Habits). They are also given to the background coaching, which prefers
  better words and words to take that replace a habit word the answer uses;
- **Phrase of the week:** after each conversation Rust counts three- to five-word chunks the learner
  repeats across the last 30 conversations, and the background coaching (never the turn path)
  judges each new chunk once as a crutch, a calque (a word-for-word translation) or natural. One
  crutch or calque is the target at a time. The summary shows it above the other blocks: the
  phrase, since when, its uses in this conversation and in the last five, why it sounds odd (for a
  calque, one muted line under it names the native-language phrase it copies), two or
  three **Say instead** replacements and one sentence from the learner's own answer with the
  phrase and then the first replacement marked. With at most one use today a calm line says how
  many more calm conversations finish it. The target is done after three conversations in a row,
  each with at least 50 words and the phrase at most once; the card then says "Done. You dropped
  it." and the next phrase is picked. **Lock it in** (§7.1) drills the phrase first, and Eva may
  ask one question per conversation that leads into the situation without naming the phrase.
  Progress shows it under **Phrases you lean on**: weekly uses per 100 words, "This week" or "Done <date>";
- **Linking word of the week:** one word from however, instead, which, although, unless, whereas,
  on the other hand, as a result is the target at a time, chosen in Rust as the one the learner
  used least in the last five conversations among those not yet targeted. The summary shows it
  under the Phrase of the week: the word, since when, its uses in this conversation against the aim
  of two and in the last five, what it does in a sentence and a short example to try. With no use
  today the card says to use it twice next time. The target is done after three conversations in a
  row, each with at least 50 words and the word at least twice; the card then says "Done. It is part
  of how you speak now." and the next word is picked. Progress shows it under **Linking words you
  are adding**: weekly uses per 100 words, "This week" or "Done <date>";
- **Shape of one answer:** after a conversation, the background coaching (never the turn path)
  rates the learner's longest answer of at least 40 words on four parts: point, reason, example and
  wrap-up, each present, buried or missing, with one plain sentence and the same answer reshaped
  into the four parts, one sentence each, keeping the learner's ideas and adding no new facts. The
  summary shows it as the Shape of one answer card;
- **Words to take:** at most five per session across all answers, chosen in Rust: words that
  replace a habit word first, then missing words, then better words, then vocabulary fixes, in
  answer order, without repeats. Taking a word
  saves it to Learning Memory as a phrase with its source answer, so it is woven into later
  questions and counts as learned only through the evidence rules in §8. When five are taken the
  Debrief says "5 of 5 taken";
- an answer still being checked says so and its card fills in when coaching lands; one that could
  not be checked offers a retry. The conversation never waits for the Debrief;
- mistakes go to the Mistakes section (§9) as before;
- **Earlier conversations:** the Talk Start screen names the latest finished conversation
  ("Last: today · topic · Open its Debrief"); **See all** lists every one, newest first, with day,
  topic or first question, number of answers and the rule to practise. Opening one shows the same wrap-up and Debrief, with Take, Say it again and
  Practise this rule working as after the conversation; a word already saved from that answer shows
  as taken. Conversations without answers are not listed;
- no fluency or level claims.

### 7.1 Lock it in

Seeing a correction once does not stop a mistake. Lock it in drills the main mistakes of a
conversation right after its Debrief, while the answers are fresh. The exercises go from
recognising the version to keep to saying it aloud.

- **Where:** while the conversation has open mistakes, the Debrief summary opens with "Now make it
  stick." and a three-step path: 1 Lock in N mistakes (about one minute each), 2 Rehearse N
  phrases (§7.2, N the words to take of the Debrief), 3 Eva brings it back tomorrow. One card, **Lock in today's mistakes**, previews
  every chosen mistake (the rule, what was said struck through, the version to keep with the
  changed words marked) and offers one primary action, **Lock it in**, and a quiet **Not now**.
  Beside it, "Look at these first. They make the rounds easy." is a cheat sheet with one entry per
  rule of the chosen mistakes (its title, its one-line summary and each chosen version with its
  changed words marked and "— not" what was said, with that mistake's explanation, the calque note
  when the mistake is a calque, and its Use / Not pair underneath), then "Words to remember" with the words taken
  so far, each with its meaning, its example and Hear it. While Lock it in is offered, the summary
  has no **Practise this rule** button. **Not now** only folds the card; the mistakes stay in the
  Mistakes queue and nothing waits for it. With no open mistakes the summary stays as it is. It
  works the same from an earlier conversation. The offer is read again while background coaching
  lands, so a mistake found late joins it until the lock-in is started.
- **Progress:** once started, the button reads **Continue** and the path shows the round. When all
  five rounds are done the card says "Locked in. They come back tomorrow." and the path moves to
  step 2.
- **Which mistakes:** up to five from this conversation, chosen in Rust in this order:
  1. a rule broken more than once in the conversation;
  2. a rule that came back from an earlier conversation;
  3. grammar before word choice and collocation;
  4. the order of the answers.

  Fixed and archived mistakes are skipped.
- **Five rounds.** Each round takes every chosen mistake once, so one sentence never comes five
  times in a row:

| Round | Exercise | Checked by |
| :--- | :--- | :--- |
| 0 (**Fix it**) | the learner's own sentence with the wrong words highlighted and a one-line hint of the kind of problem; type a fix (**Check**), say it (**Say it**) or press **Show me**; one try, then the version to keep appears | this Mac, with the fix check of §9.3; spoken input also passes with extra words around the right wording |
| 1 | **Choose**: two versions of the sentence, what was said and the version to keep, in a fixed order for each mistake; pick the one to keep | this Mac |
| 2 | **Fill the gap**: the version to keep with the changed words hidden; type them | this Mac, exact after normalising case, punctuation and contractions |
| 3 | **Write it**: what was said; type the whole version to keep | this Mac against the version to keep and the lesson's accepted variants, after the same normalising |
| 4 | **Say it**: what was said; say the version to keep aloud | local transcript, the corrected wording in order |

- The hidden words are the changed words the Debrief marks, so no exercise waits for the lesson.
- **Fix it** has one try and no second try: the version to keep, its explanation and, after a
  typed miss, the typed diff show right after the answer. **Show me** gives the version to keep
  without a check and counts as a miss. A lock-in already in progress from before this round
  continues without it.
- **Every card** shows Eva's question and the sentence the learner said. In Choose, the card shows
  the learner's own sentence from the conversation with a blank where the mistake was, and the two
  versions, centred under it, fill the blank; when the sentence cannot be found it shows the two
  bare versions. The mistake is never practised without its situation. After an answer the card
  shows the version to keep with the changed words marked, and the whole explanation and the Use /
  Not pair once the lesson is ready (until then, the Debrief's explanation). The lesson explains why,
  not only what: it names the pattern, says when it is used and when it is not, and says why the
  learner's version does not work. A miss says "Not quite — here is the version to keep". A missed
  Write it first shows "You wrote:" with the wrong and extra words struck and the missing words
  marked.
- **A miss** in Choose, Fill the gap, Write it or Say it puts the card once more at the end of the same round. That second try is practice.
- **Result:** the summary lists each mistake with the rounds passed on the first try. Rounds 2–4
  stand for steps 1–3 of the Mistakes ladder (§9.3). A mistake moves past each of those steps it
  passed on the first try, counting from step 1 and stopping at the first miss. A correct first
  try in Fix it adds one more step, a stronger pass than choosing or typing from the answer; Show
  me or a miss adds nothing. The step is capped at 4 and never goes down. It is due the next day and then follows the ladder.
- **Finish later** keeps the progress. Opening the conversation or its Debrief resumes the lock-in
  intact. Everything is checked on this Mac, with no AI call.
- **The run** is a full page: a header with the round bar (Fix it · Choose · Fill the gap · Write
  it · Say it) and Finish later, then one card per exercise. After an answer the card says "Right." or "Not
  quite — here is the version to keep." with the version to keep, Hear it, the explanation, the
  calque note when the mistake is a calque, its Use / Not pair and **Next**. The calque note is one
  muted line, "Copies Russian “когда речь идёт о”", in the native language set in Settings; it
  is hidden when that language is not known or differs from the one the note was written in. A miss adds "This one comes back once more at the end of the round." and the
  second try says "Once more. Practice only, it does not change your schedule."
- **End summary:** "Locked in. They come back tomorrow." lists each mistake (what was said, the version
  to keep), five dots for the rounds passed on the first try (four for a lock-in without Fix it) and "Moves to step N of 4 in Mistakes ·
  back tomorrow". **Rehearse phrases** (primary, §7.2) opens Rehearse on the same conversation;
  **Done** returns to the Debrief.

### 7.2 Rehearse

The learner takes the phrases of a conversation into their own speech by drilling each one in new
contexts: first learn it, then type it into a new sentence, then use it in a spoken answer.

- **Where:** after Lock it in, on the same conversation: the Lock it in summary offers **Rehearse
  phrases** beside **Done**, and once the lock-in is done the Debrief's card offers **Rehearse
  phrases** (path step 2, "Rehearse N phrases", becomes the current step). Also a **Rehearse** tile
  on the Start screen, to use before a free conversation, on the latest conversation of the last 14
  days whose phrases are not drilled yet; the tile is hidden otherwise.
- **Which phrases:** the conversation's Debrief words to take (§7), at most five, in the same
  order. Eva prepares the drill in the background after the Debrief; it never delays a
  conversation. While it is not ready the page says Eva is preparing the phrases and shows them
  by itself when they are ready. If the preparation failed, it says so and offers **Try again**.
- **The page** is focused, with no sidebar, like Lock it in: a header with "Rehearse", "Phrase 1 of
  3 · Learn it", a three-segment step bar (Learn it · Fill it in · Say it) and **Finish later**;
  Eva big and centred, with a short line in a glass bubble; then the card of the step. On Say it the
  bubble is Eva's question, which she says aloud when the step opens, with **Hear the question
  again**.
- **Three steps per phrase.**
  1. **Learn it:** the phrase with **Hear it** and, muted beside them, its translation into the
     native language (loaded without blocking the card; nothing when translation is unavailable;
     the rest of the card stays English); "In your answer you said “…”" when the phrase came
     from a wording the learner used; What it means, Use it when, Not when; "In other sentences"
     with two or three examples, the phrase marked, each with **Hear it**. **Got it** continues.
  2. **Fill it in:** "Type the phrase that fits. Change its form if the sentence needs it." A new
     sentence with a gap, "The missing words" and **Check**. The result says "Right." or "Not
     quite. “out” is missing.", shows what the learner wrote with the wrong and missing words
     marked, and the full sentence.
  3. **Say it:** "Answer Eva’s question aloud. Use <phrase>." The microphone with a hint. The
     result says "You used it." or "Not quite." naming the missing words, a chip per word of the
     phrase (✓ said, · missing) and "You said: “…”". The check is local; no AI call.
- **A miss** (Fill or Say) adds "This one comes back once more at the end." That step returns once,
  after the last phrase: the header reads "Once more at the end · N left" and the step says "Once
  more. Practice only." A second try never comes back again.
- **Finish later** leaves at once. Reopening resumes at the same step: Rust keeps the attempts.
- **Summary** when no step is left: "N new phrases to use." and "Try one of them in your next
  conversation."; one row per phrase with its meaning and a chip, "First try" (Fill and Say right
  the first time) or "Second try". **Done** leaves.
- No schedule changes, no score and no change to Memory, Mistakes or evidence. Speech is
  transcribed locally and no raw audio is kept. The conversation never waits for Rehearse.

## 8. Learning Memory

- **Phrases** are stored locally with their source answer. Memory is the learner's reference and
  dictionary (§8.2): phrases now, rules worth knowing, such as the English tenses, later. Mistakes have
  their own section (§9).
- Due items return as short spoken tasks ("Here is a situation — answer using …") and are woven
  into later conversation questions: Eva steers toward one saved word in her reply to the 1st
  answer and then every 3rd one, never in mistake practice. She asks a natural question on the
  current topic whose best answer would use the word, and never names it or changes topic abruptly.
  Words taken in a Debrief come first (oldest due, from an earlier session), then a due mistake.
  A word is steered toward at most once per session, and the conversation never waits for it.
- The Debrief shows **✓ Used on your own: <phrase>** on the card of the answer where a taken word
  was used without help, and lists those words in its summary. They come from the usage review that
  runs in the background after the session, so they appear once it has finished. With help, slipped and unjudged uses never show there.
- Optional shadowing: listen to an AI sentence and repeat it.
- A review has up to six due items. Before a new spoken session, the learner can choose a
  two-minute warm-up of up to three due phrases, or Skip today. An unfinished review resumes
  intact, including its saved first answers.
- The target stays hidden before the first answer. Show phrase makes the attempt visibly cued;
  after the first answer, a model sentence is available to listen to and shadow. Retries and
  shadowing are practice only. AI preparation never blocks recording, skipping or ending review.
- Status (`new → learning → improving → stable`, `archived`) changes only from real evidence:
  spoken recall and independent use in conversation. Cued or typed answers never count as
  independent use. The detailed rules are in TECHNICAL_REQUIREMENTS §9.
- An opened phrase shows its **kind** (phrase, phrasal verb, linking phrase or pattern, worked out
  on this Mac from the wording) and an opened mistake its category. The "In conversations" list
  shows each use as **On your own**, **With help** (the answer used help, or Eva had cued the item
  before the answer) or **Slipped back**. With help is shown but never counts as use on your own
  and never changes the status. Uses the review could not judge are not listed.
- **Say it now** on an opened, not archived phrase or mistake runs the spoken review with that
  single item, even when it is not due yet. It is scored and scheduled like any review answer.

### 8.1 Practice my usual mistakes

Mistakes (§9) offers a short spoken practice on mistakes from rules that hold two or more mistakes: five questions, about
two minutes, even when those mistakes are not due for scheduled review. Eva prepares varied
questions that invite the corrected forms, then asks them without waiting for feedback. The
learner can finish early or resume an unfinished practice. Normal coaching runs in
the background; the drill is cued practice and does not establish independent mastery.

### 8.2 The dictionary

The list on the Memory screen is the learner's dictionary: one list of everything worth remembering, whatever
added it. Mistakes stay in Mistakes (§9).

| Source chip | What adds it |
| :--- | :--- |
| Phrase of the day | the Phrases of the day step of a lesson (§9.6a) |
| Debrief | a word taken from a Debrief or saved under an answer |
| Other app | Save in the panel of words from other apps (§9.7) |
| Check-in | a sentence that used today's construction in a check-in (§9.7) |

- Each row shows the phrase, its translation into the native language (muted, only when one is set), the source
  chip, its status and the next review. A phrase added twice keeps one row with both sources.
- The list is grouped by day, newest first: Today, Yesterday, then dates ("Tue 15 Dec"). A day with a lesson
  heads its group with "Lesson · 3 phrases of the day". A Due first switch sorts by next review instead, the
  order used before.
- Filter chips above the list: All, Phrases of the day, Saved by me (Debrief, Other app, Check-in), Due today.
  Search matches the phrase, its forms, the meaning and the translation, so a native-language word finds the
  phrase. Show archived keeps its place.
- An opened entry shows what it means, the translation, the pattern, two examples with Hear it, where it was met
  (the learner's sentence from the conversation, the lesson's Use answer or the app it came from) with Open its
  Debrief or Open the lesson, the next review, the In conversations list (§8), and Say it now, Archive and Delete.
- The translation is made once through the translation path of selection translation and kept with the entry; a
  new native language translates again.

## 9. Mistakes

A sidebar section of its own (Talk · Mistakes · Memory · Settings) that turns the mistakes found in
answer reviews into short lessons, so the same mistake stops coming back. Everything stays in plain
English (principle 5); a word in an explanation can be translated on demand (§4.2).

### 9.1 What is kept

- Every mistake from an answer review, from its first occurrence: Eva's question, what the learner
  said, the corrected version with the changed words marked, and when it happened.
- **Rule.** Each mistake belongs to one rule from a fixed list (for example *Past Simple vs Present
  Perfect*, *subject–verb agreement*, *word order in questions*, *articles*, *word choice*). A
  mistake is "back again" when the same **rule** is broken again, not only the same words: the
  wording of real mistakes rarely repeats, the rule does.
- **Lesson**, prepared in the background after the review: why it was wrong in two or three short
  sentences, the rule with a contrast ("*I worked there* — finished time / *I have worked there* —
  up to now"), two short examples, and, for a word-choice mistake, the word to learn with its
  meaning. The lesson never blocks anything; until it is ready the mistake shows what was said and
  the correction.

### 9.2 The Mistakes screen

- **Practise** (primary): a session of up to six exercises from the mistakes that are due, about
  five minutes, one exercise per mistake. **Say it better** (primary): a review of earlier answers
  (§9.5). **Talk it through**: the spoken five-question practice (§8.1).
- The list is grouped by rule, the rule that comes back most often first. A group shows its name,
  how many mistakes it holds, how many are fixed, and a short rule card that opens the full rule.
- A mistake opens as a card: the question, what was said, the corrected version, the lesson,
  **Hear it**, **Practise this** (that mistake only, even when it is not due), **Archive**.
- A practice session can also be started for one rule group.

### 9.3 Exercises

Each mistake climbs a ladder; one exercise per mistake per session:

| Step | Exercise | Checked by |
| :--- | :--- | :--- |
| 1 | **Fill the gaps**: the corrected sentence with the changed words hidden; type them | this Mac, exact after normalising case, punctuation and contractions |
| 2 | **Fix it**: the learner's original sentence; rewrite it correctly | this Mac, with the fix check below; otherwise "Check it" asks the AI in the background |
| 3 | **Say it**: see what was said, say the corrected sentence aloud | local transcript, the corrected wording in order |
| 4 | **Use it**: a new question that needs the same rule; answer aloud in your own words | the AI in the background; the result appears when ready |

- **The fix check** reads a rewritten sentence in every Fix it step (here, Fix yesterday §9.6a, Lock it in §7.1
  and the Debrief). It is local and looks at the item's own mistake first:
  - *Fixed*: the answer matches the version to keep or an accepted variant.
  - *Fixed with a slip*: the main mistake is fixed, and all that differs is at most two articles or prepositions,
    or up to three words in another place. For an article or preposition mistake every article or preposition has
    to be right, but another mistake of the original may stay. For a word order mistake the order has to be right.
    It passes; "You fixed the mistake. One small thing to tidy up:" shows the slip against the version to keep.
  - *Missed*: the original sentence, or a change that leaves the marked part as it was.
  - *Different*: anything else. This Mac cannot tell a right alternative from a wrong one, so it neither passes
    nor calls it wrong: "Different from our version. It may be right too."
  - Choose, Fill the gaps and Write it stay exact: there the sentence itself is the exercise.
- Every exercise shows Eva's question and what the learner said. A mistake is never practised
  without its situation.
- A mistake without a ready lesson gets **Choose** (§7.1) in place of its step. A pass does not
  move the step.
- A run left unfinished for 7 days is planned afresh when it is opened.
- A pass moves the mistake one step up and schedules it later; a miss keeps the step, shows the
  correct answer with the lesson, and brings it back the next day.
- After a miss the learner can try once more at once; the retry is practice and does not move the
  step.
- A mistake is **fixed** after passing step 4 on two different days. A fixed mistake leaves the
  due queue but stays in its group.
- **Back again:** when an answer review finds the same rule broken again, the new mistake joins the
  group, and the rule's open mistakes return to step 1 and are due at once. The group shows "Came
  back in a conversation" with the date.
- The wording is calm: "Not quite — here is the version to keep", never "Wrong".

### 9.4 Elsewhere in the app

- The Start screen has no mistakes card: the sidebar badge on Mistakes shows what is due, and the
  Lock it in pill (§4.3) covers the latest conversation.
- The wrap-up review stays as it is; each reviewed answer links to its mistake card.
- The Debrief summary shows **Lock it in** (§7.1) while the conversation has open mistakes. Only
  when it has none and the conversation broke a grammar rule that has a lesson does it show a
  **Rule to practise** block: the rule broken most, its one-line summary, "N times in this
  conversation · M open", a "Came back" chip when an earlier conversation broke it too, and
  **Practise this rule**, which starts a Mistakes run for that rule and opens it. The two are never
  shown together.
- Progress shows the rule that eased as a **Before / After** pair with dates: the earliest mistake of
  that rule next to a later answer of the learner's own where it was used correctly. That is an
  answer Eva steered toward the rule and coaching found no mistake of that rule in, else a correct
  spoken attempt in a practice run of the rule. Without such an answer, the earliest mistake is shown
  with its more natural form.
- The sidebar shows how many mistakes are due, like Memory. The count includes the earlier answers
  that are due in **Say it better** (§9.5).

### 9.5 Say it better

Seeing a better version once does not make it stick; saying it again from memory days later does.
**Say it better** runs the Debrief's review across all conversations to consolidate it.

- **Which answers:** a run holds up to five answers from conversations before today whose coaching
  has a better version and at least one word to take or corrected fragment. The longest waiting
  come first; an answer whose words to take the usage review already saw the learner use on their
  own comes last, since those words are already in use. The action is off while no answer is due.
- **A card:** shows Eva's question and what the learner said. The learner says a better version
  aloud first, from memory ("Say your answer again, a bit better"). Only then does the card show
  "Here is the version to keep", with the changed words marked, and the two lists of §7 (words to
  take, corrected fragments) with what was said. The comparison is the one Say it again uses (§7),
  made on this Mac. There is no AI call and no score. Skip leaves the answer due.
- **Schedule:** an answer is a pass when every word to take and every corrected fragment was said.
  A pass moves it up the ladder 1, 3, 7, 14 days (first due today); a miss brings it back the next
  day. After two passes on different days it leaves the queue. The state is kept per answer, in
  Rust, and survives restarts.
- The result is practice: it changes no Memory status, evidence or Mistakes ladder.
- The wording is calm: "You said it. This one comes back in 3 days.", "Not all of it yet. This one
  comes back tomorrow.", "You said it twice. This one is yours now."

### 9.6 Retell 4/3/2

A fluency drill, not a conversation. The Start screen has a **Retell 4/3/2** tile under Other practice; it opens its own
screen. Eva gives one prompt and says the rule in one line: the same story, in 4, then 3, then 2
minutes. **Another prompt** moves to the next one, and a field takes the learner's own.

- Prompts are built on the device from the learner's data, with no provider call, so the prompt is
  there at once. In order: Eva's questions from finished conversations of the last 14 days that the
  learner answered in under 20 words (most recent first, a full retelling is the second chance;
  retellings, mistake practice and very short questions are skipped); then prompts from the profile
  (role, stack, interests; the name is never used); then the fixed list of ten, which also stays the
  fallback when there is no data. A prompt retold in the last 7 days is skipped.
- Each prompt shows where it came from under it ("From your conversation on Tuesday", "From your
  profile", "From Eva's list"). A prompt the learner writes has no source line.

- Each round is recorded without pressing anything, ends when the countdown reaches zero (or at
  **Finish this round**) and is transcribed locally. Between rounds Eva only says "Again, in 3
  minutes." and "Last time, in 2 minutes." Nothing waits on a provider or on analysis.
- After round 3 a result card shows four lines computed on the device from the transcripts and
  timings, each as three points with one calm reading: words per minute, pauses longer than a second
  per minute, fillers per 100 words (the plain words of the habits list), and how much of round 1's
  content words came back in round 3.
- The run is saved as a session of its own kind: its minutes count in Progress, the speaking
  activity grid and the sidebar block, but it has no answers, so coaching, Mistakes, the usage review and habits leave it
  alone.
- **Review round 3** is optional: it adds only the last round as one answer to the session, queues
  the usual background coaching for it and opens its Debrief. That review does not create Mistakes.

### 9.6a Lesson of the day

One button on Start runs a lesson in a fixed order: Fix yesterday, Phrases of the day, a conversation with Eva,
its Debrief, Lock it in, saying the opening question again, and a one-screen result. The standard lesson takes
30–45 minutes; the long one (about an hour) adds Listen before the conversation and Write after Say it again. The card on Start says "Start lesson",
then "Continue lesson" with the next step, then "See result" once the lesson is done; a new lesson is ready the next
day.

- Every step has Skip this step, and Finish later leaves the lesson; Continue lesson returns to the same step.
- Before the day's lesson starts, the card offers Standard · 30–45 min or Long · about 1 hour. The choice is
  remembered for the next days; once the lesson has started its length stays. The step strip and "step N of M"
  show only the steps of that length.
- Fix yesterday takes up to six of the learner's own mistakes, chosen once a day: those due on the review ladder
  (oldest first), then one mistake for each rule that came up in more than one conversation, then the mistakes of the
  last lesson's conversation. Archived and fixed mistakes never come back here.
- Each item shows Eva's question, the learner's own sentence in its situation with the wrong part marked, and a
  one-line hint. The learner types or says the fix and gets one try, or picks Show me. Then the version to keep shows
  with why, and the learner says it aloud once; Next moves on with or without saying it.
- Checking is local (the fix check of §9.3) and never waits for AI. A fix, also one with a small slip beside it, moves
  the mistake one step up the ladder with the usual spacing (1, 3, 7, 14 days); a miss or Show me keeps the step and
  brings it back tomorrow. Saying it aloud is practice and does not change the schedule.
- A *different* answer is not called wrong. It keeps the step and comes back tomorrow for now, while Eva checks it in
  the background and the learner goes on. If it is right the mistake moves up as for any fix; if not it stays a miss.
  The card, when still open, shows the result with one line why. A check that fails is tried again the next time the
  step is opened or answered that day.
- With nothing to fix the step is not needed: the lesson starts at Talk, which says so, and the result reads Nothing
  due.
- Phrases of the day teaches three to five phrases the learner needed lately, chosen once a day and never taught
  again on a later day. In order: words the learner was missing and upgrades from the Debriefs of the last two weeks,
  corrections of Russian patterns (calques), the replacement for the phrase of the week, the linking word of the week,
  then other Debrief words. With fewer than three the set is topped up from a built-in set of common work phrases.
  Each phrase is saved to Memory under that day (§8.2) and enters its review schedule (first review the next day).
- Each phrase is met on one card: where it came from (the learner's own words), the phrase with Hear it and its
  pattern, what it means, when to use it and when not, the learner's sentence rewritten with it, words it often goes
  with, and two work examples to hear. The material comes from what Claude Code prepared in the background after
  each conversation, or from the learner's own corrected sentence when nothing was prepared.
- Before the new phrases, **Back from earlier** brings up to three phrases of earlier days whose Memory review is
  due (oldest first). Each shows a native-language sentence and asks "Say it in English"; the learner answers by
  voice (Type instead and Use tiles are there). The answer only has to contain the phrase or one of its forms; the
  sentence then shows in English with the phrase marked. A spoken answer with the phrase counts as a Memory review
  answer and moves the phrase up its schedule; with tiles, typed, missed or Show me it stays due and comes back
  tomorrow. Without a native language, or before the translation is ready, the English meaning shows
  instead of the native sentence, as in Build. With nothing due the part is not shown.
- Then every phrase is practised in three rounds, each round over all phrases: build a sentence, fill the phrase
  into the gap of a new sentence (a first-letter hint, Check or Show me), and answer Eva's short question using
  it, by voice or typed. Building and filling are checked locally.
- **Build** shows a sentence in the native language from Settings, about a situation from the learner's own
  conversations where the phrase was needed ("Мне нужно разобраться с этой ошибкой до релиза"), and English word
  tiles: the words of its English version plus one or two distractors. The English sentence is new: it is never a
  Meet example or the learner's rewritten sentence, so it cannot be built from memory of the card. Distractors are
  near misses for this phrase: the learner's own wrong word when the phrase came from a mistake (the calque's word,
  the plain word it replaces), otherwise a wrong particle or look-alike ("keep track on"). Every tile placed in a
  row reads as one sentence; tapping a placed tile returns it.
- Check accepts every order on the sentence's list of accepted versions (case and punctuation do not matter), as
  long as the phrase stands in it as one piece and no distractor is left in. A miss marks the tiles that are out
  of place. After Check or Show me the English sentence shows with the phrase marked and Hear it, and the learner
  says it aloud once; Next moves on with or without saying it. Saying it is practice and changes nothing.
- Claude Code writes the English Build sentence, its accepted versions and distractors with the rest of the
  phrase's material in the background after each conversation; built-in phrases carry their own. The
  native-language sentence comes from the translation path of selection translation (the cache, then Gemini,
  then Claude) when the day's set is picked, and is kept with the phrase. When no native language is set or the
  translation is not ready, Build shows the English meaning instead of the native sentence, with the same tiles.
  The answer only has to contain the phrase, one more try is allowed; whether the sentence is right is left to the
  Debrief. A summary lists each phrase as Ready to use or Needs practice and leads to Talk.
- Picking and checking never wait for AI. With no phrases the step is not needed.
- Today's phrases, with the learner's answer to each question, are what the later steps of the lesson read.
- In the long lesson, Listen comes after the phrases. Claude Code writes Eva's answer to today's opening question
  in the background from the moment the lesson starts: five to seven short spoken sentences that use the phrases
  of the day. The learner first listens with the text hidden (Show the text reveals it with the phrases marked),
  then catches the phrases: the text comes back with up to four gaps where the phrases of the day were, the learner
  types what Eva said (Hear each sentence again, Check, Show the answers; case, punctuation, articles and other forms
  of the phrase do not matter). Then the learner shadows Eva one sentence at a time (Hear it, Slower, say it) and
  sees how many of its words were heard, with the missed ones marked. All checks are local and never wait for AI.
- When Eva's answer is not ready on reaching Listen, the step says so in one calm line, with the reason when
  Claude Code failed, and Next: Talk skips it. Nothing waits for it; if the answer arrives while that screen is
  open, Listen opens.
- Talk opens with a plan: the topic and each phrase of the day with what it means and an example sentence, and
  one minute to think. Start now skips the wait; at 0:00 Talk opens by itself. With no phrases the plan shows the
  topic only.
- In the lesson's conversation the phrases are pinned above the composer ("Phrases 1 / 3"). A phrase ticks as soon as
  an answer contains any of its forms; the check is local and never calls AI. Eva asks questions where an unused
  phrase fits, and when one fits her question her reply carries a short hint, "Good moment for: …", written in the
  same reply so nothing extra is awaited. The hint is shown, never spoken. Once every phrase is used the hints stop.
  These hints are the only help shown during a conversation; corrections still wait for the Debrief. A conversation
  started outside the lesson has no pins or hints.
- Skipping Talk leaves nothing to debrief or lock in, so those two steps are not needed and the lesson moves on to
  Say it again.
- The lesson Debrief is short: it opens with up to three main fixes, the first three Lock it in would drill
  (§7.1 order), each with the learner's sentence, the version to keep with the change marked, why, and a chip
  when it came first for a reason (Phrase of the week, Repeated today, Came back). All answers opens the full
  Debrief (§7) one answer at a time, with a way back to the fixes. The fixes fill in as answers are checked
  ("Still checking 6 of 10 answers. The list may change."), and Lock it in or Next is always there; answers
  that could not be checked say why. With nothing to fix it says "Nothing to fix today". The Debrief outside
  the lesson is unchanged.
- Below the fixes, on a day with phrases, the lesson Debrief lists the phrases of the day ("Phrases of the day ·
  2 of 3 used"): each phrase with the learner's sentence that used it, or "Not used this time". A phrase counts as
  used when one of its forms is in one of the learner's answers; the check is local, never waits for AI, and is
  the same one the Talk step and Say it again use.
- Lock it in starts only once the Debrief is ready. While Eva still reviews the answers it says so; when the
  conversation left nothing to lock in it says that and moves on.
- Say it again asks for the conversation's opening question as the story and tells the learner to use the fixes from
  Lock it in and today's phrases, named. When the speaking pace is below target it is three rounds of 2:00, 1:30 and 1:00; otherwise one round
  of 2:00. The result card shows the pace of the last round.
- After it, a local check (no AI) looks for each Lock it in fix in the retelling: Kept the fix, Came back (the old
  wording again) or Not said this time. A fix that came back misses a step on the ladder, so it returns tomorrow.
  The same check as the Debrief looks for each phrase of the day: Used both times, New in Say it again, Only in the
  conversation or Not used yet.
- In the long lesson, Write comes after Say it again: Write for work (§9.8) with the phrases of the day as chips
  under the draft, each ticked once one of its forms is in the message. Done moves on to the result.
- The result shows the pace of the conversation next to the pace of the retelling against the target, one row per fix
  with what was heard, one row per phrase of the day with its sentence from Say it again, a Back tomorrow list of what Fix yesterday will bring (the fixes that came back today are
  marked), and each step as Done, Skipped or Nothing due, with Open its Debrief for the conversation. In the long
  lesson Listen reads how many phrases were caught and sentences shadowed.
- The conversation never waits for the lesson; the lesson only follows what the learner finishes.

### 9.7 Check-ins from the menu bar

Practice comes to the learner while they work, so it does not depend on opening the app. Eva sits
in the menu bar whenever the app runs; a click opens a small glass panel that never scrolls. It
shows the phrase of the hour with a primary Say it in English, the rows below and a footer line
saying what prompts do next (on with Busy 1 h, quiet until a time with Resume, or why they wait).
The check-ins:

- **Small talk** — a spoken conversation of about two minutes, the usual voice session with a
  two-minute goal. Its answers get the usual Debrief, minutes and Progress.
- **Self-talk** — the learner says for up to a minute what they are doing right now; the recording
  stops itself at 60 seconds. The local transcript goes to Claude Code in the background, which picks
  one or two fixes in the Debrief lesson shape: what they said, the better version, why, a Use/Not
  contrast and, for a word-for-word copy, the native-language source. The fixes are saved to
  Mistakes, where they get their lesson and enter the review ladder; nothing to fix says so. The
  audio is discarded after transcription and the transcript itself is not stored.
- **Say it in English** — a short sentence in the native language about the learner's work («Я
  сегодня устал, однако продолжаю работать»), with the target named under it (a due phrase, one of
  today's phrases of the day or an open Mistakes rule). The learner says or types it in English. Claude
  Code (Sonnet) checks that the target is used in a grammatical sentence that keeps the meaning, and the
  panel shows what they said, a natural version and, on a miss, one short why. A spoken answer on a
  phrase moves its review date as a Memory review does; a typed one and a rule leave the schedule
  alone. Sentences are written ahead in the background from About you, so the next one shows at once.
  The kind is available only when a native language other than English is set; the panel says so
  otherwise. A result stays until **Done**; after a miss **Say it again** retries the same sentence.
- **Due today** — the first due phrase or mistake as a one-item spoken review; the answer moves its
  review date as in Memory.
- **Your focus** — the rule from the latest Debrief with open mistakes; it starts the two-minute
  talk with Eva steering toward that rule from the first answer.

Only one conversation runs at a time: while one is open in the app, small talk and focus send the
learner there.

**Nudges** are opt-in and off by default (Settings › Check-ins): how often (Rarely, Sometimes or
Often: up to 3, 6 or 10 a day), quiet hours (default 19:00–09:00) and weekdays only. A nudge is an ordinary macOS
notification that alternately offers a sentence to say in English and a minute of self-talk, plus a dot on Eva in the menu bar; clicking it opens the
panel. With **Show prompts as a card at the top right** on (Settings › Check-ins, off by default) the same prompt is a glass
card in the top-right corner instead of a notification: the offer (Say it in English, Fix it again when the target is a rule, or One minute about now), the answer by voice or typed, and a result that stays until Done. × means Later and Busy
sits behind it (hover or long press); either folds the card into a pill with Undo for 3 seconds. A card left alone for a minute slides out and counts as ignored. The card never takes the keyboard until the learner
chooses to type. Either way the nudge waits for a breakpoint and keeps the gap, the cap and the back-off. macOS holds it back during Focus, and it is
withdrawn after 20 minutes, which counts as ignored for the back-off only: nothing piles up and
nothing is shown to the learner. Finishing any check-in resets the gap; Busy holds
nudges for an hour and Resume ends it early; closing the panel is Later. No streaks, no counters of missed check-ins.

**Prompts at breakpoints** (opt-in, Settings › Check-ins; evidence and examples in
[research/proactive-practice.md](research/proactive-practice.md)) replace the clock-driven nudge. A
small card slides in at the top right with one prompt the learner answers in place by voice or by
typing, in under a minute:

| Kind | The learner | Content from |
| --- | --- | --- |
| Say it in English | says a Russian work sentence in English with the target («Я сегодня устал, однако продолжаю работать» → *however*) | Phrases of the day, due phrases, About you |
| Fix it again | says a Russian cue that leads into an open mistake rule | Open Mistakes |
| One minute about now | answers a question about the moment ("Back from a call — what was decided?") through the self-talk path | The breakpoint and, opt-in, the frontmost app's kind |
| Due phrase recall | hears the meaning and says the phrase in a sentence | Due phrases |
| Quick gap | types the missing phrase | Phrases of the day |

The native-language sentence is only the cue; the answer and the feedback are English. A sentence
that keeps the meaning and uses the target passes; the card shows it, a natural version and, on a
miss, one short why, and the answer moves the review date as a Memory review does. Kinds rotate,
the same kind never twice in a row.

A prompt waits for a breakpoint: back from idle after 3 minutes, a call ended (another app released
the microphone), a switch of app after 20 minutes in one, the start of the day. It never comes while
the learner types, another app holds the microphone, a full-screen app is in front, Focus is on, in
quiet hours or on a weekend with weekdays only. Prompts keep at least 45 minutes apart and at most six
a day (Rarely 3 · Sometimes 6 · Often 10). An untouched card slides away after 60 seconds; **Later**
waits for the next breakpoint; **Busy** holds an hour. Each ignored or Busy prompt doubles the gap up
to three hours, three in a row end prompts for the day, and any answer resets the gap. Only the
prompt's kind, phrase, time and outcome are kept, for the gap and the rotation.

**One minute about now** asks one concrete question instead of "what are you doing". The breakpoint
chooses it ("Back from a call — what was decided?", "Start of the day — what's the plan for
today?"). With **Ask about the app in front** on (off by default, Settings › Check-ins) the kind of
the frontmost app chooses it instead, except right after a call: editor or IDE, terminal, browser,
chat, call app, docs and notes, design ("You're in the editor — what are you fixing and why?"); any
other app keeps the breakpoint's question. The kind comes from the app's bundle id, needs no
Accessibility access and is never stored or logged; no app name, window title or content is read.
The question leads the notification and the panel's self-talk, and the answer runs the self-talk
path unchanged (a minute, one or two fixes to Mistakes).

**The desktop widget** (macOS, small and medium) shows one phrase of the hour: the phrase, its
meaning and, on the medium size, when to use it and an example with the phrase marked. The phrase
comes from today's phrases, else the due ones, else the built-in constructions, and changes every
hour; the menu-bar panel and the check-in card show the same one for the same hour. The footer says
"Say it" and, for today's phrases, shows four dots. The whole widget is one tap: it opens the panel
on Say it in English for that phrase. It has no buttons, counts or streaks, follows light and dark,
and never shows anything the learner said.

**Words from other apps** (macOS, opt-in, off by default; Settings › Words from other apps). The
learner selects a word or a short phrase in any app (a doc, Slack, the browser) and presses a
shortcut (default ⌃⌥E, any modifier with one letter, digit or Space). A small panel opens next to
the pointer with the words, their meaning, the translation into the native language and one
example sentence, all made on this Mac as in §4.2; the sentence around the selection, when the app
shares it, only helps choose the meaning. **Save** puts it into Memory as a phrase card: first review
tomorrow, then the usual schedule, so it can come back as a due check-in and in Eva's questions. An
existing card says "Already in Memory." With nothing selected the panel offers a field to type the
word. Reading the selection needs macOS Accessibility access: the panel and Settings explain it and
ask only after the learner turns the feature on or presses Allow access.

### 9.8 Write for work

Practice for the written English of the learner's job, then the same message aloud. The Start screen has a **Write for work** tile
under Other practice; it opens its own screen with the steps Write, Check and Say it. It is not a conversation, nothing
is sent to Slack or GitHub, and nothing is saved.

- **Kinds:** Slack reply, PR review comment, incident update, email to a client, written standup. Each gives one
  realistic situation from a curated list (who writes, the message, what the learner knows, and what to write), with the
  stack and role from About you filled in. **Another situation** moves to the next one.
- **Check:** the learner types the message (at least three words) and the Claude Code CLI (Sonnet) reviews four things:
  correctness, tone (polite, direct, fitting the kind), concision and natural phrasing. The screen shows a calm
  "reading it" state for about 20 seconds; a failure keeps the draft and offers Try again.
- **Feedback:** four boxes with a short note each, the learner's message corrected as a typed diff, and for each fix the
  words the learner wrote, the better words and one plain sentence of why. **Hear it** reads the better message.
- **Say it:** the better message is cut into at most four parts. For each part the learner reads it (or hears it), taps
  **Hide it and say it**, and speaks it from memory; **Peek** shows it again. Local transcription and a local word
  check mark each word said or missing; extra words are ignored. **Say it again** or **Next part**. The last screen lists
  each part as "All said" or "N words missed".
- Raw audio is discarded after transcription. The feedback is not part of Mistakes or Memory.

## 10. Settings

Microphone choice with a short record/playback check; conversation provider and API key; voice
(natural local voice or a system voice) and rate; personal glossary and profile; hands-free pause
length; local data and privacy notes; native language for on-demand word translation; check-in
nudges and words from other apps (§9.7).

**Claude Code sign-in.** Background analysis (Debrief, Write for work, Lock it in, reviews) runs on
the Claude Code CLI, whose sign-in lapses about every 30 days. The app checks it without a model
call (`claude auth status --json`, 5 s limit) and, when it is signed out, expired, ends within three
days or the CLI is missing, shows a calm notice with the command to run (`claude auth login`, or the
install command first), a Copy button and Check again; the check also repeats when the window
regains focus. The notice appears on Start, above the lesson steps, in the Debrief and in Settings.
It says that talking still works but Eva cannot check answers, and it never blocks a conversation.
See `apps/desktop/src/features/claude-login/flow.md`.

## 11. Later

Post-MVP ideas and their order are in [ROADMAP](ROADMAP.md#after-the-mvp).

## 12. Success signals

- The learner practises at least 10 minutes on most days.
- The time between the AI question and the start of the answer shrinks.
- Help is opened less often for the same question types over time.
- Saved phrases appear in later independent answers.
- The learner reports that structuring a spoken answer feels easier.
