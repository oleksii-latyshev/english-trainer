# Word capture panel

A small window that opens next to the pointer when the learner presses the word shortcut in any app.
It shows the selected word or phrase with its meaning, the translation into the learner's language
and one example sentence, all made on this Mac by the F13 helpers (`translate_text`,
`explain_text`). **Save** puts it into Memory as a phrase card: the first review is tomorrow, then
the usual schedule, so it can come back in the menu-bar check-ins and in Eva's questions.

The panel is a third webview (label `word-capture`) that loads `index.html?window=word-capture`;
`src/main.tsx` renders `WordCaptureApp` for it, without the router or the sidebar. It hides when it
loses focus or on Escape.

## Shortcut, selection, panel

```mermaid
sequenceDiagram
    actor Learner
    participant Hotkey as global shortcut (Rust)
    participant Service as WordCaptureService (Rust)
    participant Selection as AccessibilitySelection
    participant Window as word-capture window
    participant Panel as WordCapturePanel
    participant Lookup as lookUpAtom

    Learner->>Hotkey: selects text in another app, presses the shortcut
    Hotkey->>Service: capture (on its own thread, on key release)
    alt Accessibility access granted
        Service->>Selection: read
        Selection-->>Service: focused element's selected text and its value, or a copy (clipboard put back)
        Service->>Service: trims the words, keeps the sentence around them as context
    else not granted
        Service->>Service: a capture that only says access is needed
    end
    Service->>Window: placed next to the pointer, shown, event "word-capture" with the capture id
    Window->>Panel: refreshCaptureAtom (event, first mount or window focus)
    Panel->>Service: current_word_capture
    alt access needed
        Panel-->>Learner: why access is needed and Allow access (request_word_capture_access)
    else nothing selected
        Panel-->>Learner: "Select a word or a short phrase first" and a field to type it
    else words
        Panel->>Lookup: text
        par
            Lookup->>Lookup: translate_text (context only for the captured text)
        and
            Lookup->>Lookup: explain_text → meaning and example
        end
        Lookup-->>Panel: each part as it arrives, or its error message
    end
```

A new capture or a typed word interrupts the previous lookup (`runtime.fn`), and a result for an
older text is ignored, so a slow answer never fills in the wrong word.

## Save

```mermaid
sequenceDiagram
    actor Learner
    participant Panel as WordCapturePanel
    participant Save as saveWordAtom
    participant Rust as save_captured_word
    participant Memory as LearningService

    Learner->>Panel: Save
    Panel->>Save: the word and the meaning when it is ready
    Save->>Rust: invoke
    Rust->>Memory: was it already a card that is not archived? then save_phrase (no source turn)
    alt saved
        Rust-->>Panel: card and already_saved
        Panel-->>Learner: "Saved to Memory. First review tomorrow." or "Already in Memory."
        Learner->>Panel: Open Memory (open_in_main_window /memory) or Close
    else IpcError
        Rust-->>Panel: the message, Save stays available
    end
```

Nothing is stored before Save: the capture lives only in memory in Rust until the next one replaces
it, and the clipboard copy used as a fallback is restored right away.
