# Voice settings flow

Settings › Voice: engine, the ten natural voices, speed. The choice is stored by
`core/voice-preference`; the sample is synthesized by the downloaded model through
`synthesize_natural_voice` and played by `core/speech` (`previewNaturalVoiceAtom`). When the local voice is unavailable
the host passes the system voice picker in `systemVoices` (the feature's own `SystemVoices`, fed by the app layer).

## Check the local voice

```mermaid
sequenceDiagram
    actor Learner
    participant Settings as VoiceSettings
    participant Atom as naturalAvailabilityAtom
    participant Service as core/speech Speech
    participant Ipc
    participant Command as prewarm_natural_voice

    Learner->>Settings: opens Settings
    Settings->>Atom: useAtomValue
    Atom->>Service: prewarm
    Service->>Ipc: invoke("prewarm_natural_voice")
    Ipc->>Command: IPC
    alt model present and started
        Command-->>Settings: true, the voice list is shown
    else model not downloaded
        Command-->>Settings: false, the download row, a "not downloaded" notice and the system voices are shown
    else model present but start failed
        Command-->>Settings: error, an "unavailable" notice with Retry and the system voices are shown
    end
```

## Download the natural voice

The model is not bundled on either platform. While `get_voice_model_offer` says it is not installed,
Settings › Voice, the voice step and the microphone step of first run show the same row
"Download Eva's natural voice (~123 MB)" (`VoiceModelDownload`). The state lives in `core/speech`
(`voiceModelOfferAtom`, `downloadVoiceModelAtom`, `voiceModelProgressAtom`), so every row shows the same
progress and the download keeps running when the learner leaves the screen.

```mermaid
sequenceDiagram
    actor Learner
    participant Row as VoiceModelDownload
    participant Atoms as core/speech voice-model atoms
    participant Rust as voice context (download_voice_model)
    participant Files as <app data>/voice-models
    participant Avail as naturalAvailabilityAtom

    Learner->>Row: presses Download
    Row->>Atoms: downloadVoiceModelAtom
    Atoms->>Rust: invoke with a progress channel
    Rust->>Files: resume or create <name>.tar.bz2.partial (Range request when bytes are kept)
    loop about 200 steps
        Rust-->>Row: downloaded and total bytes (progress bar)
    end
    alt Cancel pressed or the connection drops
        Rust-->>Row: cancelled or failed, the partial file is kept, the row shows Download or Try again
    else size or SHA-256 mismatch
        Rust->>Files: delete the partial file
        Rust-->>Row: failed, "did not match its checksum and was discarded"
    else archive verified
        Rust->>Files: unpack safely into <name>.extracting, rename to <name>
        Rust-->>Atoms: offer { is_installed: true }
        Atoms->>Avail: refresh, the helper starts with the downloaded model
        Row-->>Learner: "Eva's natural voice is downloaded." then the voice list
    end
```

## Choose a voice

```mermaid
sequenceDiagram
    actor Learner
    participant Settings as VoiceSettings
    participant Pref as naturalVoiceAtom
    participant Preview as previewNaturalVoiceAtom
    participant Service as core/speech Speech
    participant Command as synthesize_natural_voice

    Learner->>Settings: selects a voice (click or arrow keys)
    Settings->>Pref: set({ engine: natural, voiceId }) saved at once
    Settings->>Preview: start(voiceId)
    Note over Preview: a running preview is interrupted first, its audio stops
    Preview->>Service: preview(sample, voiceId, saved speed)
    Service->>Command: IPC, WAV bytes decoded with WaveAudioSchema
    Service-->>Preview: audio
    Preview->>Service: plays until it ends or is interrupted
```

## Replay, stop and leave

```mermaid
sequenceDiagram
    actor Learner
    participant Settings as VoiceSettings
    participant Preview as previewNaturalVoiceAtom

    Learner->>Settings: presses a voice's play button
    Settings->>Preview: start(voiceId), the selection is unchanged
    Learner->>Settings: presses it again while it plays
    Settings->>Preview: Atom.Interrupt, audio stops
    Learner->>Settings: switches to System or leaves Settings
    Settings->>Preview: interrupt, or the atom is released and its scope closes
```

## Sample fails

```mermaid
sequenceDiagram
    participant Preview as previewNaturalVoiceAtom
    participant Availability as naturalAvailabilityAtom
    participant Settings as VoiceSettings

    Preview->>Preview: synthesize or playback fails (IpcError, IpcDecodeError, AudioOutputError)
    Preview->>Availability: refresh, the local voice is checked again in the background
    Preview-->>Settings: failure, an alert says the sample could not play
    alt the check says unavailable
        Availability-->>Settings: system voices replace the list, Retry local voice is offered
    end
```

## Change the speed

```mermaid
sequenceDiagram
    actor Learner
    participant Settings as VoiceSettings
    participant Pref as speechVoiceAtom

    Learner->>Settings: picks 0.9x, 1.0x, 1.1x or 1.2x
    Settings->>Pref: set({ ...pref, rate })
    Note over Pref: Talk speech reads the same atom, the next sample uses it too
```

## First run list

`VoiceList` is the compact variant for first run: the ten natural voices as one grouped list with a
play button per row, and the speed. It shares `useNaturalVoicePicker` with `VoiceSettings`, so
choosing a voice stores it, plays the sample and a second press on the play button stops it. While the
local voice is loading or unavailable a notice replaces the list.
