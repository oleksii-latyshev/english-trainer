# English Trainer

Practise **speaking** English with Eva, an AI partner on your Mac that answers in about two seconds,
helps you structure an answer and brings back the phrases worth remembering.

macOS · Apple Silicon · local speech recognition · your history never leaves the Mac

![The Start screen: how and what to talk about, a phrase to say again today and speaking activity](docs/images/start-screen.webp)

## Features

- **Talk** — a voice conversation, push-to-talk or hands-free; Eva answers in a natural local voice
  while the reply is still streaming, and you can interrupt her
- **Help while speaking** — a frame, phrases and a model answer before you start, and a "Stuck"
  rescue in the middle of an answer
- **Review after the conversation** — every answer gets a more natural version and one reason on the
  wrap-up; the conversation never waits for it
- **Learning Memory** — saved phrases and recurring mistakes come back as a spoken review, a
  warm-up and a practice of your usual mistakes
- **Write, then speak**, text chat and on-device translation of a selected word or phrase
- **Eva grows** from a seed to full bloom as you speak, and the Dock icon grows with her
- **Private by default** — Whisper runs locally and raw audio is discarded; only the transcript goes
  to the AI provider

What each feature does and how it works: [FEATURES.md](FEATURES.md).

## How it works

```mermaid
flowchart LR
  mic["Microphone<br/>Web Audio · 16 kHz PCM"] --> ui["React UI<br/>screens · Effect · atoms"]
  ui <-->|"typed IPC (ts-rs)"| core["Rust core<br/>sessions · learning rules"]
  core --> stt["whisper.cpp<br/>local speech recognition"]
  core -->|"streamed reply"| live["Gemini API · Apple on-device<br/>conversation"]
  core -.->|"background"| bg["Claude Code (Sonnet)<br/>coaching · wrap-up · review"]
  core --> db[("SQLite<br/>history · Memory")]
  core --> tts["Supertonic 3<br/>local natural voice"]
  core --> tr["Apple Translation<br/>word lookup"]
  tts -.->|"busy or slow"| sys["macOS voices"]
```

The reply streams to the UI and is spoken sentence by sentence; coaching, help and the wrap-up run
in parallel and never block the next turn. Details: [ARCHITECTURE](docs/ARCHITECTURE.md).

## Run it locally

Requires Bun, Rust, Xcode Command Line Tools and `brew install whisper.cpp`.

```bash
bun install
bun run dev
```

Speech model, AI keys, checks and building the app: [`docs/SETUP.md`](docs/SETUP.md).

## Windows

An unsigned installer is built by the [Windows installer workflow](.github/workflows/windows-installer.yml)
on every `v*` tag and on demand.

1. Open the workflow run in GitHub Actions, download the `english-trainer-windows-installer` artifact
   and run the `.exe`. SmartScreen warns about an unknown publisher: choose **More info → Run anyway**.
2. Create a Gemini API key and paste it in Settings.
3. Install Claude Code with its **native installer** and log in. The npm package starts through
   `claude.cmd`, which passes long prompts badly.
4. Speech recognition runs on the GPU through Vulkan (NVIDIA, AMD or Intel graphics drivers include it) and
   falls back to the CPU when there is no Vulkan driver. The installer is small (about 30–60 MB): the speech
   model (465 MB) and Eva's natural voice (about 123 MB) are downloaded in the app. The first-run microphone
   step and Settings (Speech recognition, Voice) both offer **Download**; until the voice is downloaded Eva
   speaks with a system voice.

Data lives in `%APPDATA%\com.user.english-trainer` and is separate from the Mac.

## Documentation

| | |
| :--- | :--- |
| [Features](FEATURES.md) · [Product](docs/PRODUCT_SPEC.md) · [Roadmap](docs/ROADMAP.md) · [Design](docs/DESIGN.md) | what is built, what it does, what is next, how it looks |
| [Architecture](docs/ARCHITECTURE.md) · [Technical requirements](docs/TECHNICAL_REQUIREMENTS.md) | runtime structure and contracts |
| [Code requirements](CODE_REQUIREMENTS.md) · [`docs/engineering/`](docs/engineering) | how code is written: layers, Effect, Rust, tests |
| [Contributing](CONTRIBUTING.md) · [AGENTS.md](AGENTS.md) | issue → PR workflow; entry point for AI coding agents |

## License

[AGPL-3.0-or-later](LICENSE).
