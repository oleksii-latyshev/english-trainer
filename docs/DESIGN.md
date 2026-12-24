# Design

The approved visual design is the **glass design canvas**:
<https://claude.ai/artifact/2JbngoUp7LVQToZZgzzmuK> — Start, Talk (all turn states, help, stuck,
translate), Wrap-up, Review, Write-then-speak, Mistake practice, Memory, Settings, First run, Growth,
app icon, components, and the row "Check-ins at work" (top-right card, menu-bar panel, widget; #370). It supersedes the earlier violet canvas and the HTML prototypes (in git history).

Every element of the canvas is either built or listed in [ROADMAP](ROADMAP.md); none is dropped
silently. Light boards exist for Talk and Start; the other screens follow their tokens. The Start board "Start — simple" is built: Eva on top, one accent mic button (the `invite` state and `hero` size of `RecordButton`; the ready mic colour of the recording screens is unchanged), a summary line with Change, Other practice tiles and the sidebar's "Last 30 days" block. Not yet designed: the
"Your own character" card.

## Principles

1. **Voice first.** The microphone state is the most visible thing on screen; typing is secondary.
2. **One next step.** At any moment one action is obvious: listen, speak or continue.
3. **The conversation never waits for coaching.** Feedback arrives later, quietly: a marker in Talk, the full review on the wrap-up.
4. **Graduated help.** Frame → phrases → example, each step more revealing.
5. **Calm, not gamified.** No streak pressure, no red failure states for language mistakes;
   mistakes read as "More natural: …", never as errors. Growth is a reward, never a punishment.
6. **Short, plain English UI text**, with room for ~30 % longer strings for a future localisation.

## Platform

- macOS Tauri WebView. Default window 1280×800, minimum 960×640 (sidebar collapses to an icon rail);
  must also work at 1440×900 and full screen.
- React + Tailwind v4 + our UI kit in `apps/desktop/src/shared/ui/` (Base UI primitives styled with Tailwind on
  the tokens below, defined once as `@theme` variables in `apps/desktop/src/app/styles.css`); custom drawing only
  for the voice visual and Eva.
- Fully keyboard operable: Space hold = push-to-talk, Esc = cancel / stop Eva, H = help, S = stuck,
  ⌘↩ = send typed text.
- Respect Reduce Motion (static fallbacks), WCAG AA contrast, states never by colour alone.

## Visual language

| Token | Value |
| :--- | :--- |
| Ground | `#05070C`, soft radial glow |
| Glass inset | white 4 % + line 8 % (rows inside a card) |
| Glass card | white 5.5 % + line 11 % + top highlight 16 % + shadow `0 24px 60px -24px` black 65 % + `backdrop-filter: blur(28px) saturate(170%)`, 24 px radius |
| Sky glass | accent 16 % + accent line 42 % + glow 60 % (selected, learner turn) |
| Accent (Eva, primary actions) | sky `#6CC4FF`, text on it `#04192C` |
| "More natural" | green `#8BE3A9` |
| Attention | amber `#F5C26B` (no red) |
| Text | `#F2F5FA`, secondary `#A9B3C4`, tertiary `#8E99AC` |
| Buttons | primary: accent fill, pill, 700, glow; secondary: white 8.5 % + line 14 %, 600; every tone shares the height of its size (md 40 px, sm 32 px); quiet: white 6 % + line 10 %; round mic 56 px |
| Controls | switch 42×26 (on: accent + glow, off: white 16 %); segmented control: white 8.5 % track, selected white 16 %; chip selected = sky glass, default = quiet |

Light theme (TalkLight, StartLight; `:root[data-theme="light"]` in `apps/desktop/src/app/styles.css`):

| Token | Value |
| :--- | :--- |
| Ground | gradient `#F4F8FC → #EAF1F9 → #EEEAF8`, glows sky `rgba(108,196,255,.42)` and lilac `rgba(160,140,255,.3)` |
| Glass card | white 58 % + inner white edge + top highlight + shadow `0 20px 50px -24px rgba(30,60,110,.28)`, same blur |
| Raised control | white 66 %, selected segment white |
| Lines | ink `#0E1726` at 8 % (dividers), 6 % (soft) |
| Accent | `#0B74DE` for fills and text, white text on it; sky `#6CC4FF` only in glows; learner turn and selection = accent 11 % + line 22 % |
| "More natural" / Attention | `#16683A` / `#A85F00` |
| Text | `#0E1726`, secondary `#4A5568`, tertiary `#5B6676`, links `#0B6BCB` |
| Type | SF Pro (system font): large title 34/700, title 20/700, message 15/1.45, secondary 13, label 11/700 caps |

Layout: floating glass sidebar (Talk · Mistakes · Memory · Progress · Settings, microphone status at the bottom; Eva's growth card follows with growth); screens put Eva large and
centred on top; Talk floats a translucent chat over Eva (video-call feel), hands-free and pause as
header pills; 8 px spacing grid.

## Eva

Eva is the conversation partner and the mascot: **Mochi** — a squishy cloud-white blob with rosy
cheeks and a smile — with a **sprout** on top that grows with speaking (see the stage bullet below).

- Six designed faces: idle, listening (looks at the learner), thinking (glance away), speaking,
  happy, asleep (paused). The ten moods the app uses map onto them: processing → thinking,
  encouraging → idle, curious → listening, concerned → idle.
- Sprout stages 0–5 (seed, sprout, two leaves, bud, bloom, full bloom) show how far Eva has grown
  (rules in [TECHNICAL_REQUIREMENTS](TECHNICAL_REQUIREMENTS.md) §9.3); every Eva in the app
  draws the real stage. With Show growth off she has no sprout and the sidebar card is hidden;
  progress is still kept. The start greeting shows her asleep while she naps. The sidebar card opens
  the Growth screen (stage strip, how Eva grows, today). `DEFAULT_EVA_STAGE` is only the fallback of
  the drawing component.
- She appears on Talk, the start greeting, review, first run and the app icon — never twice on one
  screen. Colours (body, eyes, leaves, bloom) are adjustable in Settings › Eva; locked leaf and
  bloom colours are listed but not selectable.
- On Talk she sits on her own stage above the conversation and never overlaps it, so no message
  scrolls under her. On windows up to 1000 px tall the stage shrinks. The fold button beside her
  folds her into the session header as a small avatar with one state word (Your turn, Listening,
  Thinking, Speaking, Paused, Needs a fix). Selecting the avatar unfolds her, and the choice is
  remembered between sessions.
- Animation: Full breathes, blinks and sways her leaf; Gentle only sways the leaf; Still changes
  faces and nothing else. The system Reduce Motion setting always stops all three.
- App icon: Eva at stage 1 on a sky-blue squircle. The Dock setting offers Eva, Dark and Light (the
  board's Tinted style). The Eva Dock tile grows with her: it shows her current stage on the sky
  squircle, and falls back to the bundle icon while growth is hidden. Sources are in `apps/desktop/assets/icons/`.

## Call with Eva

The voice talk fills the window like a call, without the sidebar, and follows the app theme. Order
from the top: topic with "Call with Eva · time" and chips, Eva with one status line, captions
(newest at the bottom, fading at the top), help and the microphone control when a press is needed,
then the control bar: Mute, Captions, Type a word, End call (danger). Words Eva corrected are bold
in the ok colour. Eva shrinks when the window is short or a field or help panel is open. Board:
[CallTeacher](https://claude.ai/artifact/2JbngoUp7LVQToZZgzzmuK#artboard-CallTeacher).

## Turn states

The voice visual, the microphone control and the status label always agree.

| State | Eva | Microphone control |
| :--- | :--- | :--- |
| Idle | calm | "Press to speak" / Space |
| Listening | reacts to the learner's level | level meter, Stop, Stuck |
| Auto-listen | listening + clear "Listening…" cue | prominent Cancel (Esc) |
| Transcribing | short processing cue | disabled, "Transcribing…" |
| Review & send | calm | editable text, countdown, Send now, Re-record |
| Thinking | thinking | disabled or "Speak anyway" |
| Eva speaking | moves with her voice | Interrupt |
| Paused | asleep, microphone released | Resume |
| Error | concerned | one sentence + one fix ("Retry", "Open Settings", "Switch to Apple on-device") |

While a session is active the microphone stays open (macOS orange indicator), so Pause is always
visible. A reply from the on-device backup model carries a subtle "on-device" marker.

## Check-ins at work

Boards: the canvas row "Check-ins at work" —
[card offers](https://claude.ai/artifact/2JbngoUp7LVQToZZgzzmuK#artboard-CheckInCardOffers),
[card answering](https://claude.ai/artifact/2JbngoUp7LVQToZZgzzmuK#artboard-CheckInCardAnswer),
[menu-bar panel](https://claude.ai/artifact/2JbngoUp7LVQToZZgzzmuK#artboard-CheckInMenuPanel),
[widget](https://claude.ai/artifact/2JbngoUp7LVQToZZgzzmuK#artboard-CheckInWidgetHour),
[light theme](https://claude.ai/artifact/2JbngoUp7LVQToZZgzzmuK#artboard-CheckInLight). Behaviour is
in PRODUCT_SPEC §9.7. The owner settled the open choices on 2026-12-18: × means Later with Busy behind
it, a result stays until Done, and the widget keeps its quiet "Say it" hint.

Every surface outside the window is read in 2–3 seconds: Eva small (16 px on the card, 20 px in
the panel, 14 px on the widget) and calm, the kind as a short label, the cue or phrase as the
largest text, one primary action. No coloured icon tiles, no counts of what was missed.

**Top-right card.** A glass card 360 px wide, 16 px from the right edge and 8 px under the menu bar;
it slides in from the right and never takes keyboard focus unless clicked.

| Part | Look |
| :--- | :--- |
| Header, 24 px | Eva 16 px · kind (12/600 secondary: Say it in English, Fix it again, One minute about now, Remember the phrase, Fill the gap) · timer when recording · × |
| Cue | 17/600; a Russian cue in «», an English question as is; shrinks to 13 secondary while answering |
| Target chip | sky glass, 26 px: "Use **however**", "Rule: **agree** without “am”" |
| Actions | primary pill 40 px (Say it, Talk for a minute, Done, Say it again) + one 40 px round secondary (Type instead, Hear it) |
| Answer timer | 3 px accent line along the bottom edge, drains over 60 s, pauses on hover |
| Live transcript | 17/600, the target marked (accent 20 %), the newest words tertiary, an accent caret; level bars beside Done |
| Result | pass: green check + "You used *however*"; miss: amber dot + "Almost — one fix" (never red). Then "You said" (14 secondary), "More natural" (16/600 green, target marked) and, on a miss, one short why in a glass inset. It stays until Done; it never closes by itself |
| Later / Busy | × = Later; Busy behind it on hover or a long press (no separate buttons); afterwards a 48 px pill ("Later — at your next break", "Quiet for an hour, until 15:10") with Undo for 3 s |

**Menu-bar panel.** A glass popover 340 px wide that never scrolls: header (Eva 20 px, "Phrase of
the hour · 14:00", Settings gear), the phrase in a glass inset (22/700, meaning, example with the
phrase marked), the primary "Say it in English", then quiet 52 px rows with a monochrome icon (Due
today with a count chip, Your focus, One minute about now, Small talk), and a footer line saying
what prompts do next with "Busy 1 h" or "Resume". A started check-in shows the card states inside
the panel with Back.

**Widget.** Small 170 × 170 and medium 364 × 170 on the glass widget ground: Eva 14 px and the hour,
the phrase (21/700, wraps to two lines before it shrinks), the meaning; medium adds "Use it when" and
an example with the phrase marked. A quiet "Say it" with a mic and four dots for today's phrases sit
at the bottom; the whole widget is one tap that opens Say it in English for that phrase. It reads in
the monochrome desktop rendering (no meaning carried by colour) and follows the system light/dark
appearance. No buttons, streaks or counts.

