# Platform flow

Which operating system the app runs on, so the interface offers only what exists there: Apple
on-device is macOS-only, and the wording names the right computer and settings path. Rust is the
source of truth; the frontend never sniffs the user agent.

## Read the platform

```mermaid
sequenceDiagram
    participant Component as ProviderList / SystemVoices / privacy copy
    participant Atoms as platformAtom
    participant Service as PlatformService
    participant Ipc
    participant Command as get_platform
    participant Rust as platform::current

    Component->>Atoms: useAtomValue(offersAppleOnDeviceAtom / platformWordingAtom)
    Atoms->>Service: get
    Service->>Ipc: invoke("get_platform")
    Ipc->>Command: IPC
    Command->>Rust: current()
    Rust-->>Command: macos or windows, from the build target
    Command-->>Ipc: Platform
    Ipc-->>Service: decoded with PlatformSchema
    Service-->>Atoms: AsyncResult.Success
    alt not loaded yet or failed
        Atoms-->>Component: unknown platform: macOS wording, Apple on-device not offered
    else loaded
        Atoms-->>Component: platform wording; Apple on-device offered only on macOS
    end
```
