# Shadow your answer flow

From a Debrief answer card, the learner shadows the better version of their own answer chunk by chunk. The local
voice plays a chunk of three to eight words, the learner repeats it, the words are transcribed on the device and
Rust checks them, then the next chunk. A short summary closes the run. The screens own where the action appears:
the Debrief passes the better version to `ShadowIt` through `renderShadow`, as it passes words through
`renderTake`, so `coaching-note` and this feature never import each other.

## Shadow the better version

```mermaid
sequenceDiagram
    actor Learner
    participant Card as Debrief answer card
    participant Shadow as ShadowIt
    participant Speech as core/speech playback
    participant Capture as core/answer-capture
    participant Rust as model_answer (Rust)

    Learner->>Card: Shadow it (next to Hear it)
    Card->>Shadow: the better version
    Shadow->>Shadow: shadowChunks(text): split at punctuation and linking words, 3 to 8 words each
    Shadow->>Speech: play chunk 1
    loop each chunk
        opt Hear it, or Slower
            Learner->>Speech: play the chunk again
        end
        alt Say this chunk
            Learner->>Capture: record, transcribed on the device, raw audio discarded
            Capture-->>Shadow: transcript
            Shadow->>Rust: check_shadow_chunk(chunk, transcript)
            alt checked
                Rust-->>Shadow: each word heard or missed
                Shadow-->>Learner: the chunk with missed words marked, n of m words
                Learner->>Shadow: Again (same chunk), or Next chunk / Finish
            else the check failed
                Rust-->>Shadow: IpcError
                Shadow-->>Learner: Could not check this chunk, the microphone stays ready
            end
        else Skip
            Learner->>Shadow: the chunk stays unsaid
        end
        Shadow->>Speech: play the next chunk
    end
    Shadow-->>Learner: summary: chunks shadowed, words heard, each chunk with its misses
    Learner->>Shadow: Shadow again, or Close
```

The check is the one Eva's example uses (`model_answer::domain::shadow::check_take`): the transcript's words are
matched against the chunk in order (longest common subsequence), case and punctuation do not matter, contractions
match their full form and a compound counts in any spelling (hyphenated, spaced or joined), as in Say it. Nothing is
stored: the run lives in `shadowRunAtom` until the learner closes it or leaves the card.

While another answer holds the microphone (Say it again on any card), the record button waits with the busy reason.
Leaving the card, closing the run or moving to the next Debrief answer cancels a capture in progress.
