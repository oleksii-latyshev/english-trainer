# Talk start screen

Composes the start-of-practice features for the `/` route. It owns layout and the two pieces of
ephemeral state that connect features (the practice selection and the warm-up choice); everything
that touches Rust, the open session or the router is passed in by the app layer
(`src/app/routes/talk-start`), which keeps the legacy Talk and Memory state out of the screen.

```text
TalkStartScreen
  left column   StartGreeting (Eva + greeting with the learner's name)
                ResumeCard            when a conversation is open
                ModeChoice, TopicChoice   otherwise
                ActivityCard          26-week grid, from local data
                RecentConversations   last 5 finished conversations, See all; opens their Debrief
                LengthChoice + StartBar   otherwise
                StartError            when starting failed
  right column  WarmupCard            when review data is ready
                RetellCard            when no conversation is open; opens /retell
                RehearseCard          when no conversation is open and an answer can be rehearsed; opens /rehearse
                UsualMistakesCard     when a rule has mistakes; opens Mistakes
                WeekCard              minutes spoken this week
```

Below the `narrow` breakpoint the right column stacks under the left one.

## Start a conversation

```mermaid
sequenceDiagram
    actor Learner
    participant Screen as TalkStartScreen
    participant Setup as practice-setup
    participant Warmup as review-warmup
    participant Route as TalkStartRoute
    participant Talk as core/practice-session

    Learner->>Setup: chooses mode, topic, length
    Setup->>Screen: onChange(patch)
    Learner->>Warmup: Before session or Skip today
    Warmup->>Screen: onWarmupFirstChange
    Learner->>Screen: Start talking or Random topic
    Screen->>Setup: toPracticeOptions(selection)
    Screen->>Warmup: startsWithWarmup(mode, next phrase, choice)
    alt warm-up first
        Screen->>Route: onStartWarmup(options)
        Route-->>Learner: spoken review, then the conversation
    else straight in
        Screen->>Route: onStart(options)
        Route->>Talk: startPractice(options)
        Talk-->>Learner: opens /conversation, or sets the error shown in StartError
    end
```

## What each card launches

| Control | Goes to |
| :--- | :--- |
| Continue | `startOrResumePractice` in the open conversation |
| Review now | `/memory` |
| Practice 5 questions | `startMistakePractice` (F12), then `/conversation` |
| Start retelling | `/retell` (the retell-drill feature) |
| Mock interview | `startPractice` with the chosen interview topic and `mock_interview`, then `/conversation` (mock-interview feature) |
