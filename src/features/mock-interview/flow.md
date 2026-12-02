# Mock interview flow

The "Mock interview" tile under Other practice on the Talk start screen: the learner picks HR, behavioural or technical
and a voice session starts with that interview topic plus an interview plan. The feature holds only
the tile; the plan, the follow-up decision and the "Question 3 of 6" state live in Rust (context
`conversation`, `domain/interview.rs`), and the session itself is an ordinary Talk session, so
turns, coaching, Debrief, Mistakes and Progress work unchanged.

## Start

```mermaid
sequenceDiagram
    actor Learner
    participant Card as MockInterviewCard (tile)
    participant App as TalkStartRoute (app layer)
    participant Rust as start_practice_session

    Learner->>Card: HR, Behavioural or Technical
    Card->>App: onStart(kind)
    App->>Rust: topic job_interview_<kind>, voice, no timer, mock_interview true
    Rust->>Rust: build 6 questions from the local bank (varied by day, role and stack filled in)
    Rust->>Rust: save the plan with the session
    Rust-->>App: session with opening question 1 and interview progress 1 of 6
    App-->>Learner: Talk opens and Eva asks question 1
```

## Each answer

```mermaid
sequenceDiagram
    actor Learner
    participant Talk as Talk screen
    participant Rust as send_practice_turn
    participant Eva as reply provider

    Learner->>Talk: answers question i
    Talk->>Rust: transcript
    Rust->>Rust: replay saved answers to find question i and whether it had a follow-up
    alt answer under 25 words and no follow-up yet
        Rust->>Eva: step follow_up on question i (data), interviewer persona
        Eva-->>Talk: one short acknowledgement and one follow-up
    else more questions left
        Rust->>Eva: step next_question with question i+1 (data)
        Eva-->>Talk: one short acknowledgement and question i+1, same meaning
    else last question answered
        Rust-->>Talk: scripted closing line, no provider call, interview finished
        Talk->>Talk: the line is spoken, then the session finishes into the usual wrap-up
    end
    Rust-->>Talk: interview progress (question N of 6)
```

After the last answer the Debrief of a behavioural interview also names the STAR parts that were
missing (see `coaching-note/flow.md`).
