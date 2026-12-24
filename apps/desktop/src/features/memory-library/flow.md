# Memory library flow

The dictionary under the cards on the Memory screen (PRODUCT_SPEC §8.2): every saved phrase, whatever
added it, what conversations showed about each one, and archive and delete. Mistakes live in the
Mistakes section (`core/mistakes`).

```text
MemorySearch            search field in the screen header (searchQueryAtom)
StatusSummary           "Where they are": counts of New, Learning, Improving, Stable
LibraryList             filter chips, Show archived, Newest first / Due first, the list
  day group             "Today", "Yesterday", "Tue 15 Dec" · "Lesson · N phrases of the day"
    MemoryRow           wording · translation, SourceChips, status, next review
      EntryDetail       meaning, translation, kind, status, next review, gap, own uses,
                        where you met it, EvidenceList, Say it now, Archive, Delete
DeleteMemoryDialog      asks before a delete
```

- **Newest first** (default) groups the entries by the calendar day the card was created, newest day
  first. A day's header counts the phrases of the day in it. **Due first** drops the groups and sorts
  by next review, the order Memory used before.
- **Filters** (`filterAtom`): All; Phrases of the day (a `phrase_of_the_day` origin); Saved by me (a
  Debrief, other-app or check-in origin, or no origin at all: cards saved before origins were kept);
  Due today. A card added both ways passes both filters and shows both chips.
- **Search** matches the phrase, its meaning, the conversation topic and the translation, so a word in
  the native language finds the phrase.
- Archived items are hidden unless "Show archived" is on.
- Translations filled in the background after opening arrive through `memory-translated`
  (`core/learning-memory/flow.md`); the list re-reads and the rows gain their translation.

## Show and search

```mermaid
sequenceDiagram
    actor Learner
    participant List as LibraryList
    participant Core as openedLearningMemoryAtom (core/learning-memory)
    participant Atoms as libraryAtom / shownEntriesAtom
    participant Rust as view_learning_memory

    Learner->>List: opens Memory
    List->>Core: useAtomValue
    Core->>Rust: view_learning_memory
    alt unreadable
        Rust-->>List: failure
        List-->>Learner: "Could not load Memory" + Try again
    else read
        Rust-->>Atoms: phrases
        Atoms-->>List: entries (archived hidden), filtered by the search text
    end
    Learner->>List: types in the search field, picks a filter chip
    List->>Atoms: searchQueryAtom, filterAtom
    Atoms-->>List: matching entries, or "Nothing matches" / the filter's empty text
    alt Newest first
        List->>List: groupByDay(entries) → day headers with the lesson count
    else Due first
        List->>List: dueFirst(entries) → one list by next review
    end
```

## Open a row

Opening a row shows the details and loads the evidence for that one item from Rust
(`memoryUsageEvidenceAtom`, see `core/learning-memory/flow.md`). Selecting text in a row does not
toggle it, so a word can be translated.

The kind comes from Rust: a phrase card carries `kind` (computed on read, never stored). Each evidence event is tagged by its outcome: `correct` is "On your own",
`with_help` is "With help" (the answer used help, or the item was cued first), `incorrect` is
"Slipped back". `uncertain` events are not listed. Only "On your own" feeds the "Used on your own"
count in the details. "Where you met it" lists one line per origin (the lesson of that day, the
Debrief of the conversation, another app, a check-in); a card with no origin falls back to its
conversation topic or "Saved by hand".

## Say it now

```mermaid
sequenceDiagram
    actor Learner
    participant Detail as EntryDetail
    participant Screen as MemoryScreen (sayNow prop)
    participant Route as MemoryRoute
    participant Review as spoken-review (beginItem)

    Learner->>Detail: Say it now (not shown for archived items, disabled while the microphone is busy)
    Detail->>Screen: onSay(item type, id)
    Screen->>Route: onSayNow
    Route->>Review: beginItem(item), navigate /memory/review
    Review-->>Learner: a one-item spoken review, then "Back to Memory"
```

The feature never imports the review: the route composes the two.

## Archive and delete

```mermaid
sequenceDiagram
    actor Learner
    participant Detail as EntryDetail
    participant Atom as archiveEntryAtom / confirmDeleteAtom
    participant Service as LearningMemoryService
    participant Rust as archive_learning_item / delete_phrase_card
    participant Toast

    Learner->>Detail: Archive
    Detail->>Atom: archive(entry)
    Atom->>Service: archive(item type, id)
    Service->>Rust: invoke
    alt failed
        Atom->>Toast: "Could not archive that. Please try again."
    else archived
        Atom->>Toast: "Archived. Saving it again brings it back."
        Atom-->>Detail: LEARNING_MEMORY invalidated, the list reloads
    end
    Learner->>Detail: Delete
    Detail->>Atom: pendingDeleteAtom = entry
    Learner->>DeleteMemoryDialog: Delete (or Cancel)
    DeleteMemoryDialog->>Atom: confirmDeleteAtom
    Atom->>Rust: delete (its evidence goes with it)
    Atom->>Toast: "Removed from Memory", dialog closes
```
