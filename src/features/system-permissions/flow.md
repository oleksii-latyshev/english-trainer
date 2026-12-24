# System permissions

Settings › Permissions: every permission macOS can ask for on behalf of the app, its state and what
it is for. The group only reads; the feature that needs a permission asks for it. It is hidden where
Rust answers `null` (not macOS). What triggers each request and what works without it is in
`docs/TECHNICAL_REQUIREMENTS.md` §13.

```mermaid
sequenceDiagram
    actor Learner
    participant Group as PermissionsSettings
    participant Atoms as systemPermissionsAtom
    participant Service as SystemPermissionsService
    participant Rust as get_system_permissions
    participant Mac as macOS status APIs

    Learner->>Group: opens Settings
    Group->>Atoms: reads
    Atoms->>Service: read
    Service->>Rust: invokeCommand
    alt macOS
        Rust->>Mac: microphone, notifications, Focus status, Accessibility (status only, never a request)
        Mac-->>Rust: allowed, not allowed, not asked or unknown (no answer in 2 s, or not an app bundle)
        Rust-->>Group: four rows with a state and a purpose
    else another system
        Rust-->>Group: null, the group is hidden
    else the command fails
        Rust-->>Group: "The permissions could not be read." and Retry
    end
    Learner->>Learner: changes a permission in System Settings
    Learner->>Group: returns to the window (focus)
    Group->>Atoms: refresh
```
