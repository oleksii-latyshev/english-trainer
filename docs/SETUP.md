# Setup

## Requirements

- Apple Silicon Mac, macOS 14+ (Apple on-device AI and word translation need macOS 26+ with Apple
  Intelligence enabled).
- [Bun](https://bun.com) (version pinned in `package.json`), Rust (pinned by `rust-toolchain.toml`),
  Xcode Command Line Tools.
- Whisper: `brew install whisper.cpp` (provides `whisper-cli` and `whisper-server`).

## Develop

```bash
bun install                      # also installs the Lefthook git hooks
bun run --cwd apps/desktop playwright install chromium # once per machine, for e2e
bun run dev                      # desktop app with hot reload
```

The repository is a Bun workspace with Turborepo. The desktop app is `apps/desktop`; commands run from the root.

`bun run dev:web` serves only the frontend in a browser; Tauri commands are unavailable there.

| Command | Runs |
| :--- | :--- |
| `bun run verify` | everything CI runs: typecheck, Biome, unit tests, Rust fmt/Clippy/tests, e2e |
| `bun run check:fix` | Biome format and safe fixes |
| `bun run test` · `bun run test:rust` · `bun run test:e2e` | one suite |
| `bun run --cwd apps/desktop playwright show-report` | the last e2e report with traces and screenshots |

The pre-commit hook runs the same checks as CI and never edits or stages files.

`bun run check:conventions` fails on comments and missing `flow.md` files in migrated code
(CODE_REQUIREMENTS › Principles). In Claude Code, `.claude/hooks/format-edited.sh` runs Biome with
safe fixes on every file Claude edits; it is silent and never blocks the edit.

Supply chain: `cargo deny --manifest-path apps/desktop/src-tauri/Cargo.toml check` verifies advisories, licence
compatibility with AGPL-3.0 and crate sources. Unmaintained-crate findings are enforced for our own
crates only (`unmaintained = "workspace"`); those deep in the Tauri tree are Tauri's to replace.

## Speech recognition model

Models live in the app data folder; `small.en` is used when installed, `base.en` otherwise. A fresh
install offers to download `small.en` (465 MB) in Settings › Speech recognition and in first-run setup, after
you agree. To place it by hand instead:

```bash
MODELS="$HOME/Library/Application Support/com.user.english-trainer/models"
mkdir -p "$MODELS"
curl -fL https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-small.en.bin -o "$MODELS/ggml-small.en.bin"
```

Settings › Speech recognition measures every installed model on your own recordings.

## Natural voice

The Supertonic 3 helper and runtime are pinned build assets (`apps/desktop/scripts/prepare-voice.sh`) and
ship with their licences. The model (about 123 MB) is not bundled: the app downloads it into its data folder
(first-run microphone step, Settings › Voice). On Windows, run `apps/desktop/scripts/build-voice-windows.sh` from Git Bash in a Visual Studio developer prompt.
Tests and benchmarks need a local copy of the model: `apps/desktop/scripts/fetch-voice-model.sh` downloads the pinned archive
into a cache and prints the unpacked folder. Measure real latency before changing phrase length or the helper:

```bash
export ENG_TRAINER_VOICE_MODEL=$(sh apps/desktop/scripts/fetch-voice-model.sh)
python3 apps/desktop/scripts/check-voice.py
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml voice::infra::supertonic::tests::real_bundled_voice_latency -- --ignored --nocapture
bun apps/desktop/scripts/measure-voice-gaps.ts --replies replies.json --rounds 3
```

The first fails when warm p95 generation exceeds 750 ms; the second exercises the persistent engine.
The third replays real replies (`replies.json`: an array of strings, two to four sentences each)
through the previous pipeline and the current one with the real helper and prints time to first
audio, per-phrase synthesis time, fallbacks and the silence between phrases of one sentence. Run it
on an idle Mac; every number in a pull request that changes phrase length, deadlines or padding
trimming comes from it.

## AI providers

- **Gemini API** (default): create a key in [Google AI Studio](https://aistudio.google.com/apikey)
  and paste it into Settings › Conversation AI. It is stored encrypted and bound to this Mac. On the
  free tier Google may use prompts to improve its models; only practice transcripts are sent.
- **Apple on-device**: fallback when Gemini is unavailable; bundled helper, nothing to install.
- **Claude Code (`claude`)**: background coaching, wrap-up and review material, on Sonnet. Install
  it and sign in once by running `claude`; the app finds it in `PATH`, `~/.local/bin` or Homebrew.
  The legacy Antigravity CLI (`agy`) is used only when Claude Code is missing.

Development overrides (only when the app inherits the shell environment, not from Finder):
`ENG_TRAINER_GEMINI_API_KEY`, `ENG_TRAINER_WHISPER_BIN`, `ENG_TRAINER_WHISPER_SERVER_BIN`,
`ENG_TRAINER_WHISPER_MODEL`, `ENG_TRAINER_AGY_BIN`.

## Build and install

```bash
bun run build:desktop
```

Produces `apps/desktop/src-tauri/target/release/bundle/macos/diena.app` and a DMG. Tauri builds only the
app; `apps/desktop/scripts/build-dmg.sh` then packs the DMG with `dmgbuild` (pinned, installed into a venv under
`apps/desktop/src-tauri/target`). Tauri's own DMG bundler skips the window layout when `CI=true`, and `dmgbuild`
writes it without Finder, so the installer window (background, icon positions) works locally and in
CI. The layout lives in `apps/desktop/src-tauri/dmg/settings.py`; after editing `apps/desktop/assets/dmg/background.html`, run
`bun run build:dmg-background` and commit the regenerated files in `apps/desktop/src-tauri/dmg`. Builds are ad-hoc
signed, not notarised: a downloaded build may need System Settings › Privacy & Security › Open Anyway.
The bundle identifier stays `com.user.english-trainer`, so data survives updates.

The app was called English Trainer before. `diena.app` does not replace an installed `English Trainer.app`:
quit the old app and delete it before opening the new one. Both use the same identifier and data folder, so
history, the Gemini key and models stay, and the two must never run together.

## Release

CI checks every push and pull request but builds no installer. A release tag does:

1. Set the same version in `apps/desktop/package.json`, `apps/desktop/src-tauri/tauri.conf.json` and `apps/desktop/src-tauri/Cargo.toml`
   and commit it.
2. `git tag v0.2.0 && git push origin v0.2.0`

The `Release` workflow reruns all checks on the tagged commit, refuses a tag that does not match the
version, builds the DMG and app zip, and publishes them as a GitHub release with generated notes.
