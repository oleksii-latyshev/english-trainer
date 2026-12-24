# Eva's example answer flow

The Listen step of the long Lesson of the day (see `features/lesson-of-the-day`). Eva answers today's opening
question with the phrases of the day; the learner listens with the text hidden, catches the phrases in gaps and
shadows Eva one sentence at a time. Rust owns the answer, the gaps and every check (context `model_answer`, one
row a day in `model_answers`); this feature owns the screens and the capture. Claude Code (Sonnet) writes the
answer in the background before it is needed, and nothing in the lesson or in Talk ever waits for it.

## Prepare in the background

```mermaid
sequenceDiagram
    participant Route as LessonRoute
    participant Atoms as prepareModelAnswerAtom / modelAnswerAtom
    participant Rust as model_answer (Rust)
    participant Claude as Claude Code CLI (Sonnet)

    Route->>Atoms: prepare(topic id, custom topic) while a long lesson is before or at Listen
    Atoms->>Rust: prepare_model_answer
    alt today's answer is ready, or one is being written in this run of the app
        Rust-->>Atoms: the view as it is
    else none yet, failed, or left "preparing" by an earlier run
        Rust->>Rust: today's opening question for the topic, the phrases of the day, save "preparing"
        Rust-->>Atoms: preparing
        Rust->>Claude: question and phrases as data, JSON schema, no tools (background thread)
        alt 3 to 8 sentences of at most 30 words
            Claude-->>Rust: sentences
            Rust->>Rust: save "ready"
        else the CLI failed or the reply does not fit
            Rust->>Rust: save "failed" with a reason (quota, signed_out, unavailable, timeout, other)
        end
    end
```

`prepare_model_answer` is idempotent, so the route calls it on every visit to an early step; a failed or stale
answer is written again. The question is chosen per day, so the same day always gets the same question.

## Listen, catch the phrases, shadow

```mermaid
sequenceDiagram
    actor Learner
    participant Run as ListenRun
    participant Speech as core/speech playback
    participant Capture as core/answer-capture
    participant Rust as model_answer (Rust)
    participant Lesson as lesson (Rust)

    Run->>Rust: get_model_answer
    alt not ready (none, preparing or failed)
        Run-->>Learner: Eva's example isn't ready, with the reason when Claude Code failed, Next: Talk
        Run->>Rust: get_model_answer again every few seconds while it is preparing
        Learner->>Lesson: Next: Talk, skip_lesson_step(listen)
    else ready
        Run-->>Learner: today's question, Play, the text hidden, the phrases to listen for
        Learner->>Speech: Play (the whole answer), Show the text
        Learner->>Run: Catch the phrases
        Run-->>Learner: the sentences with a gap for each phrase of the day (at most four)
        Learner->>Rust: Check: check_phrase_gap(gap, typed) for each filled gap
        Rust-->>Run: correct or not, and what Eva said
        Learner->>Run: Next: Shadow it
        loop each sentence
            Learner->>Speech: Hear it, or Slower
            Learner->>Capture: say it, transcribed on the device
            Capture->>Rust: check_shadow_take(sentence, transcript)
            Rust-->>Run: each word heard or missed
            Learner->>Run: Again, or Next sentence
        end
        Run->>Lesson: complete_lesson_step(listen)
    end
```

The gap check is lenient: case, punctuation, spaces and a/an/the do not matter, and any form of the phrase counts;
a correct gap is counted once for the result. The shadowing check matches the transcript's words against the
sentence in order (longest common subsequence); contractions match their full form and a compound counts in any
spelling, as in Say it. Shadow it in the Debrief (`features/shadow-answer`) uses the same check on chunks. Only the transcript leaves the capture; raw audio is discarded as
everywhere else. The result row of Listen reads the phrases caught and the sentences shadowed from the same view.
