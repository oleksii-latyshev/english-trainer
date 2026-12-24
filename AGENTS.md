# English Trainer agent guide

This file is the only agent instruction file: Claude Code, Codex and other agents load it directly.
There is deliberately no `CLAUDE.md`; while one exists, Claude Code reads it instead of this file.

## Where to look

The docs are large (~34k words). Open the section that answers the question — list headings with
`grep -n '^#' <file>`, then read that range — and start from the matching skill in `.agents/skills/`.
Never read a doc end to end "for context".

| Question | Source |
| --- | --- |
| How should the learner experience behave? | `docs/PRODUCT_SPEC.md` |
| What is the current priority? | `docs/ROADMAP.md` |
| Runtime boundaries, processes, providers | `docs/ARCHITECTURE.md` |
| Contracts: IPC, storage, latency budgets | `docs/TECHNICAL_REQUIREMENTS.md` |
| How code is written (normative) | `CODE_REQUIREMENTS.md` |
| Frontend / Effect / Rust / tests | `docs/engineering/FRONTEND.md`, `EFFECT.md`, `BACKEND.md`, `TESTING.md` |
| How it looks | `docs/DESIGN.md` |
| What is built and how one feature flows | `FEATURES.md` → the feature's `flow.md` |

The reference implementation of every pattern is the pilot slice: `apps/desktop/src/features/gemini-key`,
`apps/desktop/src/core/ipc`, `apps/desktop/src/core/runtime`, `apps/desktop/src-tauri/src/gemini_key`, `apps/desktop/src-tauri/src/core`. Copy its
shape.

## Product invariants

- macOS-first Tauri v2 app in `apps/desktop`. React/TypeScript owns UI and audio controls; Rust owns sessions,
  providers, persistence, metrics and learning decisions. IPC types are generated from Rust (ts-rs)
  and decoded with Effect Schema.
- Preserve the core loop: speak → fast AI reply → speak again → a review of every answer after the
  conversation → remember and review. The conversation never waits for coaching or help. Practice content is English only.
- Local STT and local SQLite are defaults. Discard raw audio after transcription unless the user
  enables retention. Ambient prompts and notifications are opt-in.
- Real-time AI providers are Apple Foundation Models (bundled helper) and the Gemini API.
  Background analysis (coaching, reviews, lessons) runs on the Claude Code CLI with Sonnet;
  Antigravity CLI (`agy`) is a legacy adapter used only when Claude Code is not installed. These are
  app runtime providers, not coding workers. Keep them behind engine traits and verify real API/CLI behaviour and latency
  before relying on it.

## Working in the code

- The repository is a Bun workspace with Turborepo: every app lives in `apps/<name>` with its own `package.json`;
  the root holds what they share (Biome, Knip, Lefthook, docs, skills). Run commands from the root: its
  scripts pass them on to the app. Layer names such as `features/` are inside `apps/desktop/src`.
- Everything is English. Code is self-describing with no comments; SOLID, KISS, DRY of knowledge
  (CODE_REQUIREMENTS › Principles). Every feature has a `flow.md` sequence diagram.
- Basic UI controls come from our kit in `apps/desktop/src/shared/ui/`; if one is missing, create it there on Base UI
  + Tailwind (`ui-component` skill). Styling is Tailwind only; no `.css` besides `apps/desktop/src/app/styles.css`.
- Frontend: layers `app → screens → features → core → shared`, features never import each other,
  side effects are Effects, state is atoms, errors are tagged values, functions use `function`,
  types use `type`, files are `kebab-case`.
- Rust: one context folder layered `domain · ports · service · infra · commands · error`; commands
  thin; `IpcError` is the only error over IPC; IPC types derive `ts_rs::TS`. After changing such a
  type run `bun run bindings` and commit the regenerated `apps/desktop/src/core/ipc/bindings` with it.
- Look things up instead of guessing: Effect 4 APIs differ from Effect 3 (e.g. `Context.Service`,
  `Schema.Literals`, atoms in `effect/reactivity`). Before using an API you have not seen in this
  repo, check the pilot, the relevant section of `node_modules/effect/AGENTS.md` (the official guide
  shipped with the package) or `node_modules/effect/dist/*.d.ts`.
- Task recipes live in `.agents/skills/` (`task`, `feature`, `ui-component`, `effect`, `e2e`, `writing`, `dod`); use the one
  that matches the task.

## Rules and what enforces them

Rules a tool enforces need no rereading: run the tool and follow its error message. Judgment is
needed only for the rows marked *review*, which the `dod` skill checks. When the same mistake is
corrected twice, add a tool check for it and a row here.

| Rule | Enforced by |
| --- | --- |
| Layers go down; features never import each other; public `index.ts` only; only `core/ipc` calls `invoke()` | Biome `noRestrictedImports` (`bun run check`) |
| No import cycles, no `any`, no enums, no default exports, no non-null `!`, no floating promises, `type` over `interface`, `kebab-case` files, exhaustive `switch` | Biome (`bun run check`) |
| No comments; every feature has a `flow.md` with a `sequenceDiagram`; no `.css` besides `apps/desktop/src/app/styles.css`; no HeroUI; every function atom declares a lifetime (`Atom.keepAlive` or `Atom.setIdleTTL`) | `bun run check:conventions` |
| No unused files, exports or dependencies | `bun run check:knip` |
| Effect APIs used correctly | `bun run check:effect` |
| IPC bindings regenerated and committed with the Rust type | `apps/desktop/scripts/check-rust.sh` (stale-bindings check, CI) |
| No `unwrap`, `expect` or `panic` in Rust | Clippy `deny` in `apps/desktop/src-tauri/Cargo.toml` |
| Biome, typecheck, conventions, knip and rustfmt before commit | Lefthook `pre-commit` |
| Tests, Clippy, Effect diagnostics, e2e and everything above on every PR | CI |
| Errors typed end to end, no swallowed `Result`, no `throw` | *review* (`dod`) |
| The conversation never waits for coaching, help or wrap-up | *review* (`dod`), e2e for flows |
| No raw audio kept, no key or transcript in logs | *review* (`dod`) |
| `flow.md` matches the changed flow; controls from `apps/desktop/src/shared/ui` | *review* (`dod`) |

## Claude Code

- Project skills are in `.agents/skills`; `.claude/skills` links to it.
- A PostToolUse hook runs `biome check --write` on every edited TS/JSON/CSS file; do not run a separate
  format pass, and re-read a file only if a later edit fails to match.
- Dev server for the browser pane: the `web` entry in `.claude/launch.json` (`:1420`, `bun run dev:web`),
  started with `preview_start`, never through Bash. Tauri commands are unavailable there; e2e fakes
  them. The real app (`bun run dev`) is for manual checks.

## Done

- Work follows the issue → PR loop in `CONTRIBUTING.md` (`task` skill): one issue, one linked branch,
  one PR, squash merge after CI is green. Nothing is pushed to `main` directly.
- A roadmap feature is not accepted because code exists; acceptance is checked in the built app on
  a physical Mac, and the PR says what was checked by hand.
- Tests run in CI, not locally: the repository is public and CI is free, while local suites load the
  Mac for minutes. Write or update the tests, push, and read the CI result. Run one test locally
  only to debug a CI failure. The PR says what CI verified and what was checked by hand.

## Codebase Memory

This repository refreshes its Codebase Memory index after Git checkout and merge via Lefthook.
Before relying on graph results after ordinary file edits, check index freshness and run
`codebase-memory-mcp cli index_repository --repo-path "$PWD"` when it is stale. Verify graph
conclusions in current source. Do not enable global auto-indexing or watching for this project.
