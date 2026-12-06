# Check-in settings

Settings › Check-ins: the opt-in nudges that bring a check-in to the menu bar. The settings live in
Rust (`check_in` context, a small file in the app data folder); this feature is the group of
controls. `core/check-in` owns the commands and the atoms.

## Change a setting

```mermaid
sequenceDiagram
    actor Learner
    participant Group as CheckInSettings
    participant Overview as checkInOverviewAtom
    participant Save as saveCheckInSettingsAtom
    participant Rust as save_check_in_settings

    Group->>Overview: read settings
    Overview-->>Group: nudges, every, quiet hours, weekdays only
    Learner->>Group: flips Nudge me or Only on weekdays, picks How often, sets a quiet time
    Group->>Group: quiet times become minutes after midnight (a half-typed time is ignored)
    Group->>Save: the whole settings value with the one change
    Save->>Rust: invoke
    alt saved
        Rust-->>Save: CheckInSettings (nudges on also asks macOS for notification permission)
        Save->>Overview: refreshed through the check-in reactivity key
    else IpcError (for example quiet hours out of range)
        Rust-->>Group: a message under the controls
    end
```

Nothing here starts a nudge: Rust decides when one is due (interval, quiet hours, weekdays, a
full-screen app in front, Focus) and a missed nudge just goes away.
