# Work role-plays flow

The "Work role-plays" tile under Other practice on the Talk start screen: the learner picks Standup,
Architecture, Estimate, Incident or Small talk and a voice session starts in that situation. The feature
holds only the tile. The brief, Eva's character, the four-step plan and the goal check live in Rust
(context `conversation`, `domain/role_play.rs`, reusing the mock-interview engine in `domain/interview.rs`).
The session itself is an ordinary Talk session, so turns, coaching, Debrief, Mistakes and Progress work
unchanged.

## Start

```mermaid
sequenceDiagram
    actor Learner
    participant Card as RolePlayCard (tile)
    participant App as TalkStartRoute (app layer)
    participant Rust as start_practice_session

    Learner->>Card: Standup, Architecture, Estimate, Incident or Small talk
    Card->>App: onStart(kind)
    App->>Rust: topic role_play_<kind>, voice, no timer, mock_interview true
    Rust->>Rust: build the 4-line plan and the brief, save them with the session
    Rust-->>App: session with the opening line, step 1 of 4 and the role-play brief
    App-->>Learner: Talk opens with the situation and goal above the dialogue
```

## Each answer and the goal check

```mermaid
sequenceDiagram
    actor Learner
    participant Talk as Talk screen
    participant Rust as send_practice_turn
    participant Coach as coaching (Claude CLI)
    participant Debrief as Debrief

    Learner->>Talk: answers step i
    Talk->>Rust: transcript
    alt more steps left
        Rust-->>Talk: Eva's next line in character, step i+1 of 4
    else last step answered
        Rust-->>Talk: scripted closing line, role-play finished
    end
    Rust->>Coach: coach the answer in the background
    Coach-->>Rust: feedback with the goal points this answer met
    Learner->>Debrief: opens the Debrief after the conversation
    Debrief->>Rust: read the conversation
    Rust-->>Debrief: status (checking, reached, not reached), points, phrases for missed points
    Debrief-->>Learner: the goal card on top, then the usual review of every answer
```

Talk never shows the goal check per answer, and the conversation never waits for coaching.
