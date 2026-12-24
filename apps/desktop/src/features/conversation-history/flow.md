# Conversation history

Two lines on the Talk start screen and the paged list of all finished conversations.

- **LastConversation:** "Last: today · topic · Open its Debrief" and See all, from the newest finished
  conversation. Hidden when there is none.
- **LockInPill:** when that newest conversation still has open mistakes (`lockInOfferAtom` in
  `core/mistakes`, phase not done), one pill: "3 mistakes from yesterday are not locked in yet · 3
  min". The day is today, yesterday, a weekday within a week, or the date (`dayName`). It opens Lock it
  in (`/lock-in/$sessionId`) through the app layer.
- **ConversationList:** a row shows the topic (or the first question of an open conversation), the
  day, the number of answers and the rule to practise when there is one. Opening a row is the app
  layer's job: the feature only reports the session id.

Rust (`list_finished_sessions`, `conversation/service/history.rs`) lists finished sessions that have at
least one answer, newest first, and returns `has_more` so the list needs no total.

```mermaid
sequenceDiagram
    actor Learner
    participant Card as LastConversation / LockInPill
    participant List as ConversationList
    participant Atoms as recentConversationsAtom / conversationPageAtom
    participant Service as ConversationHistoryService
    participant Rust as list_finished_sessions
    participant App as route (app layer)

    Card->>Atoms: read the newest row
    Atoms->>Service: page(5, 0)
    Service->>Rust: invoke
    alt no finished conversation or unreadable
        Card-->>Learner: lines hidden
    else rows
        Card-->>Learner: the last conversation, Open its Debrief, See all, and the pill when something is open
    end
    Learner->>Card: See all
    Card->>App: onSeeAll
    Learner->>Card: the pill
    Card->>App: onOpen(sessionId), opens Lock it in
    App-->>List: /conversations
    List->>Atoms: page(20, 0)
    Learner->>List: Show more
    List->>Atoms: page(20, 20) while has_more
    Learner->>List: a row
    List->>App: onOpen(sessionId)
    App-->>Learner: /conversations/:sessionId
```

Pages are atoms that are not kept alive, so the list reads again each time the screen opens and shows
a conversation finished a moment ago.
