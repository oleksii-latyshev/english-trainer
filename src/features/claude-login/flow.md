# Claude Code sign-in flow

Background analysis (Debrief, Write for work, Lock it in, reviews) runs on the Claude Code CLI,
whose sign-in expires about every 30 days. This feature checks it and, when it is not usable, shows
what to do. Screens compose `ClaudeLoginNotice` (Start, lesson, Debrief, Settings). The check never
blocks a conversation; talking works without it.

```mermaid
sequenceDiagram
    actor Learner
    participant Notice as ClaudeLoginNotice
    participant Atoms as claudeLoginAtom
    participant Service as ClaudeLoginService
    participant Ipc
    participant Command as get_claude_login
    participant Login as LoginService
    participant Cli as claude auth status --json

    Learner->>Notice: opens a screen
    Notice->>Atoms: useAtomValue
    Atoms->>Service: check
    Service->>Ipc: invoke("get_claude_login")
    Ipc->>Command: IPC
    Command->>Login: check() on a blocking thread
    alt no claude binary
        Login-->>Command: not_installed
    else binary runs (5 s limit)
        Login->>Cli: loggedIn, loginExpiresAt only
        Cli-->>Login: JSON
        alt unreadable or timed out
            Login-->>Command: unknown
        else loggedIn false
            Login-->>Command: signed_out
        else expiry in the past
            Login-->>Command: expired
        else 3 days or fewer left
            Login-->>Command: expires_soon + days_left
        else
            Login-->>Command: signed_in
        end
    end
    Command-->>Ipc: ClaudeLogin
    Ipc-->>Atoms: decoded state
    alt signed_in or unknown
        Notice-->>Learner: nothing
    else
        Notice-->>Learner: what is wrong, the command to run, Copy, Check again
    end
    Learner->>Learner: runs claude auth login in Terminal
    Learner->>Notice: returns to the window (focus) or presses Check again
    Notice->>Atoms: refresh
    Atoms-->>Notice: signed_in, notice disappears
```

Only `loggedIn` and `loginExpiresAt` are read from the CLI output; the account name, email and
organization never leave the child process.
