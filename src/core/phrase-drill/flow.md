# Phrase drill data flow

`PhraseDrillService` reads the `phrase_drill` context: `start_phrase_drill` returns the drill of one
conversation (or of the latest one with phrases left when the session id is `null`),
`answer_phrase_drill` checks one step, `retry_phrase_drill` asks for the content again after a
failure, and `updates` turns each `phrase-drills-updated` event into a stream. The run itself is
`features/phrase-drill/flow.md`. `hasPhraseDrillAtom` is true while `start_phrase_drill(null)` is
not `empty`; the Start tile reads it. `DailyPhrasesService` is the sibling for the lesson's Phrases step: `start`, `answer` and `today`
(`start_daily_phrases`, `answer_daily_phrase`, `get_today_phrases`), all decoded with the same
Schema approach and sharing the runtime. `phraseDrillUpdatesAtom` (mounted by the run and the tile)
invalidates the `PHRASE_DRILLS` reactivity key on every event, so a page waiting for the phrases
and the tile follow the background worker.

```mermaid
sequenceDiagram
    participant Tile as DrillCard
    participant Atoms as phraseDrillUpdatesAtom / hasPhraseDrillAtom
    participant Service as PhraseDrillService
    participant Ipc as Ipc / IpcEvents
    participant Rust as phrase_drill commands
    participant Worker as drill worker

    Tile->>Atoms: mount
    Atoms->>Service: updates (listen phrase-drills-updated)
    Atoms->>Service: start(null)
    Service->>Ipc: start_phrase_drill
    Ipc->>Rust: start_phrase_drill
    Rust-->>Atoms: view with state
    Worker-->>Ipc: phrase-drills-updated
    Ipc-->>Service: event decoded with Schema
    Service-->>Atoms: invalidate PHRASE_DRILLS
    Atoms->>Service: start(null) again
    alt unreadable or undecodable
        Service-->>Atoms: IpcError or IpcDecodeError, the tile stays hidden
    end
```
