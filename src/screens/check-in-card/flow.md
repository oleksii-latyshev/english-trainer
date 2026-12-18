# Check-in card screen

The whole content of the top-right card window (`index.html?window=check-in-card`, 360 px wide, no
title bar, never focused until the learner types). The screen only composes the `CheckInCard` of
the `check-in-panel` feature; the offers, the answer states and the Later, Busy and Ignored
outcomes are described there. `src/app/check-in-card-app.tsx` decides which root `src/main.tsx`
renders: like the panel, the card has no router, sidebar, first-run gate or session auto-navigation.

```mermaid
sequenceDiagram
    participant Main as src/main.tsx
    participant Gate as isCheckInCardWindow
    participant Screen as CheckInCardScreen
    participant Card as CheckInCard

    Main->>Gate: location.search has window=check-in-card?
    alt card window
        Main->>Screen: render with the theme and Eva's look applied
        Screen->>Card: nothing until Rust offers a prompt
    else other window
        Main->>Main: render the panel or the main app
    end
```
