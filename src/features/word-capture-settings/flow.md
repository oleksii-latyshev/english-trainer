# Word capture settings

Settings › Words from other apps: the opt-in switch, the shortcut and the Accessibility access
row. The settings live in Rust (`word_capture` context, `word-capture.json` in the app data
folder); `core/word-capture` owns the commands and the atoms. The group is hidden on computers
where Rust reports word capture as unsupported (not macOS).

```mermaid
sequenceDiagram
    actor Learner
    participant Group as WordCaptureSettings
    participant Overview as wordCaptureOverviewAtom
    participant Save as saveWordCaptureSettingsAtom
    participant Rust as save_word_capture_settings

    Group->>Overview: read (again whenever the window gains focus)
    Overview-->>Group: enabled, shortcut, supported, access granted
    alt switch
        Learner->>Group: Save words from other apps on or off
    else shortcut
        Learner->>Group: Change, then presses a modifier and one letter, digit or Space
        Group->>Group: shortcutFromKeys (Escape or another key keeps recording or cancels)
    end
    Group->>Save: the whole settings value with the one change
    Save->>Rust: invoke
    alt valid and free
        Rust->>Rust: normalises the shortcut, binds it (or releases it when off), stores the settings
        Rust->>Rust: turning on without access asks macOS for Accessibility access, changing the shortcut does not
        Rust-->>Overview: refreshed through the word-capture reactivity key
    else invalid, or another app owns it
        Rust->>Rust: the previous shortcut stays bound and stored
        Rust-->>Group: a message under the controls
    end
    Learner->>Group: Allow access (request_word_capture_access) while it says Not allowed yet
```
