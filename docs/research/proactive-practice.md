# Practice that finds the learner: research and concept

What makes short practice that arrives during the work day help instead of nag, and what that means
for the check-ins of PRODUCT_SPEC §9.7 (epic #371). The behaviour itself lives in §9.7; this file
keeps the evidence and the reasoning behind it.

## 1. Findings

| Finding | Evidence | What it means here |
| --- | --- | --- |
| Retrieving beats re-reading | Testing beats restudy, g ≈ 0.5 ([Rowland 2014](https://pubmed.ncbi.nlm.nih.gov/25150680/)); spacing and retrieval work best together ([Carpenter et al. 2022](https://www.nature.com/articles/s44159-022-00089-1)) | Every prompt asks the learner to produce something. Showing a phrase (the widget) is exposure; saying it is practice. |
| Spacing helps; the exact schedule matters less | Spaced retrieval beats massed, g ≈ 0.74, and expanding and uniform intervals do not differ ([Latimier et al. 2021](https://link.springer.com/10.1007/s10648-021-09595-9)) | Several short encounters with today's phrase spread over the day are worth more than one long block. The existing Memory schedule stays as is. |
| Pushed, constrained output teaches words | Swain's output hypothesis: learners improve when pushed to produce; translation tasks beat open tasks on vocabulary a week later because they block avoidance, and constrained output beats free composition for retention ([JALT, pushed output and vocabulary](https://jalt-publications.org/sites/default/files/pdf-article/36.2_art1.pdf)) | A native-language sentence that needs *however* forces *however*; "say something about your day" lets the learner avoid it. The cue is Russian, the answer and the feedback are English. |
| Interruptions cost most mid-task | Interrupting between subtasks costs less than during one ([Adamczyk & Bailey 2004](https://hci.rwth-aachen.de/materials/conferences/CHI2004/1p271.pdf)); breakpoints have lower mental workload and can be detected from activity ([Iqbal & Bailey, Oasis](https://www.microsoft.com/en-us/research/?p=161181)); high-workload interruptions slow resumption ([Iqbal & Horvitz 2007](https://www.erichorvitz.com/CHI_2007_Iqbal_Horvitz.pdf)); interrupted work comes back with more stress ([Mark et al. 2008](https://interruptions.net/literature/Mark-CHI08.pdf)) | Prompts wait for a breakpoint (back from idle, a call just ended, a switch of app after a long stretch) instead of firing on a clock. |
| Idle moments are free moments | People accept learning in waits they did not choose: WaitChatter taught ~4 words a day inside chat waits ([MIT CSAIL WaitSuite](https://news.mit.edu/2017/learn-language-while-you-wait-for-wifi-0417)); notifications feel least disruptive when the user is idle ([Mehrotra et al. 2016](https://discovery.ucl.ac.uk/1502364/1/CHI16.pdf)) | The best moments are the ones where the learner is not doing anything yet: just back at the desk, just out of a call. |
| Repeated prompts wear out; variety and rest restore them | Responses to repeated notifications shrink ([HeartSteps](https://par.nsf.gov/servlets/purl/10176924)); changing the form of a warning keeps attention ([Vance et al.](https://www.usenix.org/conference/soups2019/presentation/vance)); Duolingo's reminder bandit penalises a template it sent recently ([Yancey & Settles 2020](https://research.duolingo.com/papers/yancey.kdd20.pdf)) | Rotate prompt kinds and wording, never the same kind twice in a row, and grow the gap when prompts are ignored. |
| Habits form on a stable cue; a miss does not break them | Implementation intentions ("when X, I do Y") have d = 0.65 on goal attainment ([Gollwitzer & Sheeran 2006](https://www.socmot.uni-konstanz.de/publications/implementation-intentions-and-goal-achievement-meta-analysis-effects-and-processes)); automaticity takes ~66 days on average and a single miss does not hurt it ([Lally et al. 2010, UCL](https://www.ucl.ac.uk/news/2009/aug/how-long-does-it-take-form-habit)) | Tie practice to the same work events every day ("after a call, one sentence"). Missing one costs nothing, so nothing counts misses. |
| Broken streaks demotivate | Intact streaks raise engagement and broken ones lower it, most when people blame themselves ([Silverman & Barasch 2023](https://www.insead.edu/faculty-research/publications/journal-articles/or-track-how-broken-streaks-affect-consumer)) | No streaks, no missed counters, no mascot that panics. Duolingo's widget does the opposite ([Duo gets more panicked](https://blog.duolingo.com/widget-feature)); we keep Eva calm. |
| Self-talk is real practice but open-ended | Private speech is how L2 learners rehearse forms and plan output ([Language Teaching review](https://www.cambridge.org/core/journals/language-teaching/article/going-covert-inner-and-private-speech-in-language-learning/75DB302B89C25A27C387CC5A292CE4EF)) | A minute about what you are doing builds fluency on the learner's own topics; it ranks below targeted prompts because it lets the learner avoid what they need. |

## 2. What comparable products do

| Product | What it does | What we take / avoid |
| --- | --- | --- |
| Duolingo | Reminders chosen by a bandit with a recency penalty; widget as a reminder that, by learner feedback, works about as well as push ([blog](https://blog.duolingo.com/duolingo-widget-feature/)) | Take rotation and the widget as a quiet reminder; avoid streak guilt. |
| Anki | Learner-paced reviews; a load balancer spreads due cards evenly over days ([forum](https://forums.ankiweb.net/t/native-implementation-of-load-balance/46007)) | Never let due items pile into one day; one item per prompt. |
| WaniKani | Fixed review times; reviews pile up and learners use vacation mode to escape the pile ([community](https://community.wanikani.com/t/using-vacation-mode-when-overwhelmed/55924)) | Nothing piles up: an unanswered prompt simply goes away. |
| Speak | Learn a pattern, say it aloud, then use it in an AI conversation ([Speak](https://www.speak.com/)); reviewers find its reviews repetitive ([Languatalk](https://languatalk.com/blog/speak-app-review/)) | Same Learn → Say → Use shape, but prompts use the learner's own phrases and work context. |
| Readlang | Words saved from reading in the browser become flashcards ([extension](https://chromewebstore.google.com/detail/readlang-web-reader/odpdkefpnfejbfnmdilmfhephfffmfoh)) | Already in §9.7 as Words from other apps; saved words feed the prompts. |
| WaitSuite (research) | Vocabulary inside waits: chat, Wi-Fi, elevator ([MIT](https://news.mit.edu/2017/learn-language-while-you-wait-for-wifi-0417)) | Prompt in moments that are already idle. |

## 3. Principles

1. **Produce, do not just see.** Each prompt ends with the learner saying (or typing) English.
2. **One prompt, one decision, under a minute.** Answer in place; the result shows for a few seconds and the card goes away.
3. **Breakpoints, not a clock.** A prompt waits for a moment between tasks and never lands mid-task.
4. **Fewer when ignored, back to normal when answered.** Silence is an answer and is respected.
5. **Nothing piles up and nothing is counted against the learner.**
6. **The same few phrases all day.** Today's phrase is met on the widget, in prompts and in Talk, so it gets several spaced retrievals.
7. **Relevant to the work.** Cues are sentences a developer says at work, built from About you.

## 4. Prompt kinds, ranked

| Rank | Kind | Example for this learner | Length | Content from |
| --- | --- | --- | --- | --- |
| 1 | **Say it in English** (#367): a Russian sentence that needs today's or a due phrase | «Я сегодня устал, однако продолжаю работать» → *however* · «Давай отложим релиз, пока не починим тесты» → *hold off on … until* · «Я так и не разобрался, почему падает CI» → *figure out* | 10–20 s | Phrases of the day, due Memory phrases, About you |
| 2 | **Fix it again**: a Russian cue that leads into an open Mistakes rule | «Я согласен с этим подходом» → *I agree with* (rule: no *am* before *agree*) | 10–20 s | Open mistakes on the review ladder |
| 3 | **One minute about now** (#369): a question about the moment | Back from a call: "What was decided?" · In the editor for an hour: "What are you fixing, and why?" | up to 60 s | Breakpoint kind, opt-in app kind |
| 4 | **Due phrase recall**: meaning in English, say the phrase in a sentence | "To delay doing something you don't want to do?" → *put off* | 10–20 s | Due Memory phrases |
| 5 | **Quick gap** (silent fallback, typed) | "We need to ___ the release until Friday." → *hold off on* | 5–10 s | Phrases of the day |

Small talk (two minutes) and Your focus stay in the menu-bar panel only: they are too long for a
breakpoint. Kinds rotate; the same kind never comes twice in a row and the same phrase at most twice
a day. A sentence that keeps the meaning and uses the target passes; the card shows the learner's
sentence, a natural version and, on a miss, one short why, and the answer moves the review date as
a Memory review does.

## 5. Timing, frequency and back-off

| Rule | Recommended default |
| --- | --- |
| Moments that open a prompt | Back from idle after ≥ 3 min away · another app releases the microphone (a call ended), after 30 s · a switch to another app after ≥ 20 min in one app · launch of the app at the start of the day, after 10 min |
| Moments that hold a prompt | Typing in the last 5 s · another app holds the microphone · a full-screen app in front · Focus on · quiet hours · weekend when weekdays only |
| Minimum gap between prompts | 45 min, counted from the last prompt or any finished practice |
| Daily cap | 6 prompts (Settings: Rarely 3 · Sometimes 6 · Often 10) |
| Untouched card | Slides away after 60 s; counts as ignored |
| Later | Comes back at the next breakpoint after the gap; not counted as ignored |
| Busy | Nothing for the next hour |
| Back-off | Each ignored or Busy prompt doubles the gap (45 → 90 → 180 min, at most 180); three in a row end prompts for the day silently |
| Reset | Any answered prompt or finished check-in resets the gap to 45 min |

What macOS gives without new permissions, to verify in #368: idle time since the last input
(`CGEventSourceSecondsSinceLastEventType`), whether another app runs the microphone (CoreAudio
`kAudioDevicePropertyDeviceIsRunningSomewhere`), the frontmost app's bundle id (`NSWorkspace`), full
screen (already used). Focus is different: a notification is held by Focus automatically, but our own
card is a window, so it needs Focus status (`INFocusStatusCenter`), which asks the learner for access
and is reported unreliable for apps without the communication entitlement
([Apple forums](https://developer.apple.com/forums/thread/856012)). Screen sharing has no reliable
public signal; a call usually holds the microphone, which covers most cases.

## 6. Changes to what exists

| Today (§9.7) | Change |
| --- | --- |
| Nudge every one, two or three hours | Breakpoints, a minimum gap and a daily cap (§5) |
| Notification alternates the construction and self-talk | The top-right card (#366) with the ranked kinds of §4; the notification stays only when the card is off, and its text is the prompt itself |
| Notification withdrawn after 20 min | Card slides away after 60 s; notification keeps 20 min |
| Snooze one hour / Not now | Later / Busy with the back-off of §5 |
| A construction from a static list, one a day | Today's phrase comes from Phrases of the day; the list is the fallback on a day without a lesson |
| Panel lists five kinds in a fixed order | Today's phrase first (say it in English), then due, focus, a minute about now, small talk |
| Widget: construction or a due phrase, Next | Phrase of the hour from today's phrases (§7), never a streak or a mood |

## 7. The widget's today's phrase (#372)

The widget is exposure, so it repeats the phrases the prompts then ask for. It shows a **phrase of
the hour**: one of today's three to five phrases, then due phrases, changing every hour through a
single day timeline written once (WidgetKit spreads 40–70 reloads a day, so hourly entries in one
timeline cost no budget; [Apple](https://developer.apple.com/documentation/widgetkit/keeping-a-widget-up-to-date)).
The card, the panel and Eva's hints in Talk use the same phrase in that hour.

| Size | Content (example: *hold off on*) |
| --- | --- |
| Small | **hold off on** · delay doing something for now |
| Medium | plus "Use it when you wait for a reason" and "Let's **hold off on** the release until the tests pass." |
| Large | plus a second example, the translation «отложить, повременить с», and "Say it: «Давай повременим с мерджем до ревью»" with a tap that opens that prompt; the next phrase at the bottom |

Tapping the phrase opens the say-it prompt for it. An interactive Reveal button (hide the phrase,
show the Russian cue, tap to reveal) would make the widget itself a retrieval; it needs macOS 14
interactive widgets and is left to the design (#370).

## 8. What is stored

Per prompt: kind, phrase id, time, and outcome (answered, later, busy, ignored) — enough for the
gap, the cap and the rotation; no text, no app name. Answers go through the existing paths: review
dates in Memory, fixes to Mistakes. Audio is discarded after transcription; the self-talk transcript
is not stored; the app kind is used for the question and dropped.

## 9. Decisions for the owner

1. **Card or notification.** The card replaces the notification while it is on (recommended), or both run.
2. **Focus.** Ask for Focus status when the card is turned on and fall back to the notification without it (recommended), or show the card regardless of Focus.
3. **Defaults.** Daily cap 6 and a 45-minute gap, or quieter (3 a day).
4. **App kind for "one minute about now".** Use the frontmost app's bundle id (no permission, nothing stored) behind its own switch (recommended), or only breakpoint-based questions.
5. **Typed answers.** Allow typing in the card for the office (recommended), or voice only.
6. **Widget.** Add the large size and the Reveal button now, or later.
