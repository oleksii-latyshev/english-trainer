# Write for work flow

The learner practises the written English of their job and then says the same message aloud. Rust
owns the situations, the feedback check and the spoken check (context `work_writing`); the feature
owns the stage of the run, the draft and the capture. Nothing is sent to Slack or GitHub and
nothing is saved: leaving the screen drops the run. The conversation is never involved, so nothing
here waits on it and it waits on nothing.

| Kind | Situation it gives |
| :--- | :--- |
| Slack reply | a question from a manager or teammate in a thread |
| PR review comment | a change that needs asking for, with a kind tone |
| Incident update | what broke, who is affected, what happens next |
| Email to a client | a question or a problem from a client, with one ask |
| Written standup | yesterday, today and blockers |

## Pick, write and check

```mermaid
sequenceDiagram
    actor Learner
    participant Run as WorkWritingRun
    participant Rust as work_writing (Rust)
    participant Claude as Claude Code CLI (Sonnet)

    Learner->>Run: pick a kind
    Run->>Rust: get_work_situation(kind, offset 0)
    Rust->>Rust: curated bank, stack and role filled from About you
    Rust-->>Run: from, message, what you know, ask
    Learner->>Run: Another situation
    Run->>Rust: get_work_situation(kind, offset + 1)
    Learner->>Run: type the message, Check my message
    Run->>Rust: check_work_message(situation, draft)
    alt fewer than 3 words or over 1200 characters
        Rust-->>Run: invalid_request, nothing is sent to the CLI
    else
        Rust->>Claude: prompt and JSON schema (data, not instructions, no tools)
        Claude-->>Rust: improved, four dimensions, up to five fixes
        Rust->>Rust: validate, drop fixes that quote words not in the draft
        Rust->>Rust: typed diff of draft against improved, split improved into 1 to 4 parts
        Rust-->>Run: feedback
    end
    opt Cancel and edit while checking
        Learner->>Run: Cancel and edit
        Run->>Run: interrupt the check, back to the kept draft, a late reply is ignored
    end
    alt the check failed
        Run-->>Learner: calm notice with Try again, the draft is kept
    else
        Run-->>Learner: four boxes, the corrected message as a diff, the why of each fix
    end
```

The check is background work: the screen shows the checking state and Eva is not in a conversation.
It takes about 20 seconds on the Claude Code CLI, and a failed CLI call (signed out, quota, the
170-second timeout) returns to the draft with the reason. The check, the draft and the failure
notice live in atoms that stay alive while the write step is unmounted, so the check started there
always lands; Cancel and edit is always offered while it runs.

## Say it

```mermaid
sequenceDiagram
    actor Learner
    participant Run as WorkWritingRun
    participant Voice as createPlayback
    participant Capture as answer-capture
    participant Whisper as local transcription
    participant Rust as check_work_spoken_part

    Learner->>Run: Say it
    loop each part of the improved message
        Run-->>Learner: Part N of M, the text
        opt Hear it
            Run->>Voice: play the part
        end
        Learner->>Run: Hide it and say it
        Run-->>Learner: the part as dots, Peek shows it again
        Learner->>Capture: record, stop
        Capture->>Whisper: transcribe locally, the audio is discarded
        Whisper-->>Run: transcript
        Run->>Rust: part and transcript
        Rust->>Rust: words in order, ignoring case and punctuation
        Rust-->>Run: each word said or missing
        Run-->>Learner: word chips, "You said: ...", Say it again or Next part
    end
    Run-->>Learner: a row per part, "All said" or "N words missed", Write another, Done
```

The spoken check is local and has no provider: extra words are ignored and a missing word is marked.
A microphone or transcription failure shows its message with Cancel and, when possible, Retry
transcription. The part is checked again from the same recording only on Retry transcription.

## In the long lesson

The Write step of the long Lesson of the day renders the same run with two more inputs from the route: the
phrases of the day, shown as chips under the draft and ticked once one of a phrase's forms is in it (a local
check on whole words, case ignored), and a Next on the done stage that completes the lesson step. Without them
the run behaves as above.
