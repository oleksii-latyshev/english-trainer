# Check-in core

The typed boundary to the `check_in` Rust context, shared by the menu-bar panel and Settings ›
Check-ins. Rust owns the rules (today's construction, the due focus rule, the nudge schedule, quiet
hours, snoozing, saving a used phrase to Memory); this module calls the commands, decodes the answers
with the schemas in `core/ipc/schemas/check-in.ts` (checked against the generated bindings) and
keeps one overview atom in sync.

## Read the overview, change settings

```mermaid
sequenceDiagram
    participant Consumer as panel home or Settings
    participant Overview as checkInOverviewAtom
    participant Service as CheckInService
    participant Rust as get_check_in_overview
    participant Save as saveCheckInSettingsAtom

    Consumer->>Overview: read
    Overview->>Service: overview
    Service->>Rust: invoke (blocking thread)
    Rust-->>Overview: settings, today's construction, the phrase of the hour, focus rule or null, snoozed until or null, prompt status (on, off, busy until, focus, quiet hours until, done for today, weekend)
    Consumer->>Save: settings
    Save->>Service: saveSettings
    Service->>Rust: save_check_in_settings
    alt valid
        Rust-->>Save: CheckInSettings
        Save->>Overview: refreshed through the check-in reactivity key
    else out of range
        Rust-->>Save: IpcError, the settings stay as they were
    end
```

## After a completed check-in

`finishCheckInAtom` calls `finish_check_in`: Rust marks a shown nudge answered, resets the gap and
the back-off, withdraws a shown notification and clears the menu-bar dot. A missed nudge only
lengthens the gap; there is nothing to catch up on and nothing is shown. Closing the panel
(`hide_check_in_panel`) marks a shown nudge Later and Busy (`snooze_check_ins`) marks it Busy; Resume (`resume_check_ins`) ends the hour
early. The panel's own commands (`hide_check_in_panel`, `snooze_check_ins`, `resume_check_ins`,
`fit_check_in_panel`, `self_talk_check_in`, `open_in_main_window`) are on `CheckInService`; so are the top-right
card's (`put_off_check_in`, `ignore_check_in`, `fit_check_in_card`, `dismiss_check_in_card`,
`take_check_in_card_keyboard`) and its `cardOffers` stream, which decodes the `check-in-card-offer` event (`construction` or
`self_talk`); `next_say_it_prompt` and
`answer_say_it_prompt` are on `SayItService` and are called by the panel feature.

## When a nudge is shown (Rust)

```mermaid
sequenceDiagram
    participant Scheduler as scheduler thread (every 15 s)
    participant Service as CheckInService::tick
    participant Signals as MacSignals
    participant Watch as Watch (in memory)
    participant Decide as decide_prompt
    participant Store as check-ins.json
    participant Nudger as notification and menu-bar dot, or the card
    participant Log as diagnostics log

    Scheduler->>Service: tick
    Service->>Signals: idle, last key press, microphone in another app, front app id, full screen, Focus
    Service->>Store: settings and today's prompts
    opt the shown nudge is 20 minutes old
        Service->>Nudger: withdraw
        Service->>Store: outcome ignored
    end
    Service->>Watch: observe the readings
    Watch-->>Service: open breakpoint or none (back from idle, call ended, app switch, start of the day)
    Service->>Decide: settings, today's prompts, signals, breakpoint, now
    alt Show
        Decide-->>Service: Show(breakpoint)
        opt self-talk's turn
            Service->>Service: question from the breakpoint, or from the front app's kind (bundle id → editor, terminal, browser, chat, call, docs, design) when Ask about the app in front is on and no call just ended
            Service->>Watch: keep the question in memory for the panel (overview self_talk_question, 20 minutes)
        end
        Service->>Nudger: nudge (kind, the body — a sentence to say, or the self-talk question — and whether the card setting is on: a card instead of a notification)
        Service->>Store: prompt time, kind, outcome shown
        Service->>Watch: close the breakpoint
    else Hold
        Decide-->>Service: Hold(reason): off, weekend, quiet hours, day ended, cap, busy, too soon, no breakpoint, full screen, Focus, microphone, typing
    end
    Service->>Log: "Prompt shown/held …" when the line changes (no content, no app, no app kind)
```

## Open a page from the panel

```mermaid
sequenceDiagram
    participant Panel as panel window
    participant Rust as open_in_main_window
    participant Main as main window
    participant Listener as openRequestsListenerAtom
    participant Request as openRequestAtom
    participant App as App (useOpenInApp)
    participant Router

    Panel->>Rust: path (Debrief, Settings › Check-ins) or none
    Rust->>Rust: hide the panel, show or recreate the main window
    Rust-->>Main: event check-in-open-in-app with the path
    Main->>Listener: IpcEvents.listen decodes a string
    Listener->>Request: { path, id + 1 }
    Request->>App: effect
    App->>Router: history.push(path)
```
