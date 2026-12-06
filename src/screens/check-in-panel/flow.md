# Check-in panel screen

The whole content of the menu-bar window (`index.html?window=check-in`, 340 × 600, no title bar). The
screen only composes the `check-in-panel` feature; the views, the capture and the commands are
described there. `src/app/check-in-app.tsx` decides which root `src/main.tsx` renders: the panel has
no router, sidebar, first-run gate or session auto-navigation, so a conversation started in the panel
never moves the main window.

```mermaid
sequenceDiagram
    participant Main as src/main.tsx
    participant Gate as isCheckInWindow
    participant Screen as CheckInPanelScreen
    participant Panel as CheckInPanel

    Main->>Gate: location.search has window=check-in?
    alt panel window
        Main->>Screen: render with the theme and Eva's look applied
        Screen->>Panel: home, small talk, construction, due today or focus
    else main window
        Main->>Main: render App with the Dock icon applier
    end
```
