# Word capture core

The typed boundary to the `word_capture` Rust context, shared by Settings › Words from other apps
and the word capture panel window. Rust owns the rules (shortcut format and binding, Accessibility
access, reading the selection, saving into Memory); this module calls the commands, decodes the
answers with the schemas in `core/ipc/schemas/word-capture.ts` and keeps one overview atom in sync.

```mermaid
sequenceDiagram
    participant Consumer as Settings group or panel
    participant Atoms as wordCaptureOverviewAtom / saveWordCaptureSettingsAtom
    participant Service as WordCaptureService
    participant Rust as word_capture commands

    Consumer->>Atoms: read or save settings
    Atoms->>Service: overview / saveSettings
    Service->>Rust: get_word_capture_overview / save_word_capture_settings
    Rust-->>Atoms: WordCaptureOverview, refreshed through the word-capture key
    Consumer->>Service: current, saveWord, requestAccess, hidePanel, openMemory
    Service->>Rust: current_word_capture, save_captured_word, request_word_capture_access, hide_word_capture_panel, open_in_main_window
    Rust-->>Consumer: WordCapture or null, SavedWord, nothing
    Rust-->>Service: event "word-capture" with the capture id (captures stream)
```
