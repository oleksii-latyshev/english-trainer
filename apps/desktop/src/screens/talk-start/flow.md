# Talk start screen

Composes the start-of-practice features for the `/` route as one centred column with a single
obvious action. It owns layout and the pieces of ephemeral state that connect features (whether
Change is open, the warm-up choice and whether a start was requested); the practice selection is a
remembered preference (`practiceSelectionAtom`, see `practice-setup`). Everything that touches Rust,
the open session or the router is passed in by the app layer (`src/app/routes/talk-start`).

```text
TalkStartScreen
  StartGreeting         Eva on top, "Good afternoon, <name>", "Eva is ready when you are."
  start block           ResumeCard when a conversation is open, which replaces the three below
                        TalkButton        round accent mic button, label "Talk to Eva"
                        SelectionLine     "Speak · Work & technology · 10 min" and Change / Done
                        ChangePanel       How, Topic, Length chips and Random topic, when open
  LessonCard            "Lesson of the day" under the Talk block: Start lesson, Continue lesson (step N of 6,
                        Next: step) or Today's lesson is done with See result; hidden while a conversation is open
  quiet lines           WarmupLine        a switch, when a phrase is due and the mode is Speak
                        LockInPill        when the latest finished conversation has open mistakes
                        StartError        when starting failed
  Other practice        RetellCard, DrillCard (only when there are phrases to drill), WorkWritingCard,
                        MockInterviewCard and RolePlayCard (five work role-plays) as tiles; hidden while a conversation is open
  LastConversation      "Last: today · topic · Open its Debrief" and See all
```

The progress of the last 30 days is not here: it is the sidebar block of the app shell
(`src/app/shell/progress-block.tsx`), and the speaking-activity grid is on the Progress screen.

## Start a conversation

```mermaid
sequenceDiagram
    actor Learner
    participant Screen as TalkStartScreen
    participant Setup as practice-setup
    participant Warmup as review-warmup
    participant Route as TalkStartRoute
    participant Talk as core/practice-session

    Learner->>Screen: Change
    Screen-->>Learner: ChangePanel, button reads Done
    Learner->>Setup: picks how, topic, length
    Setup->>Screen: onChange(patch), remembered in practiceSelectionAtom
    Learner->>Warmup: switches the warm-up on or off
    Warmup->>Screen: onWarmupFirstChange
    Learner->>Screen: Talk to Eva (or Random topic)
    Screen->>Setup: toPracticeOptions(selection)
    Screen->>Warmup: startsWithWarmup(mode, next phrase, choice)
    alt warm-up first
        Screen->>Route: onStartWarmup(options)
        Route-->>Learner: spoken review, then the conversation
    else straight in
        Screen->>Screen: isRequested, the column fades and moves down (350 ms), Eva lifts
        Screen->>Route: onStart(options) in the same click
        Route->>Talk: startPractice(options)
        Talk-->>Learner: opens /conversation, where the elements drop in one by one
        Talk-->>Screen: or sets the error: the column returns and StartError shows
    end
```

The exit animation is a CSS transition that runs while the request is in flight. It never delays the
request and it is cut short when Talk opens. Under reduced motion it is a plain fade.

## What each control launches

| Control | Goes to |
| :--- | :--- |
| Talk to Eva / Chat with Eva / Write to Eva | `startPractice` with the remembered selection, then `/conversation` |
| Continue | `startOrResumePractice` in the open conversation |
| Start lesson, Continue lesson, See result | `/lesson` (the lesson-of-the-day feature; Start lesson creates today's lesson first) |
| The Lock it in pill | `/lock-in/$sessionId` of the latest finished conversation |
| Open Retell 4/3/2 | `/retell` (the retell-drill feature) |
| Open Write for work | `/write-for-work` (the work-writing feature) |
| Open Rehearse | `/rehearse` (the phrase-drill feature) |
| HR, Behavioural, Technical | `startPractice` with the interview topic and `mock_interview`, then `/conversation` (mock-interview feature) |
| Standup, Architecture, Estimate, Incident, Small talk | `startPractice` with topic `role_play_<kind>` and `mock_interview`, then `/conversation` (role-play feature) |
| Open its Debrief, See all | `/conversations/$sessionId`, `/conversations` |
