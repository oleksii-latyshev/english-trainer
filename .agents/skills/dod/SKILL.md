---
name: dod
description: Review a finished English Trainer change before it is committed or reported done — diff review, risk checklist, checks to run, manual checks to request. Use at the end of every implementation or after a subagent reports back.
---

# Definition of done

1. Read the diff (`git diff`, `git status` for new files) and compare with what was asked. Reject drift.
2. Review only risks present in the diff:
   - principles: no comments (`bun run check:conventions`), names say intent, one job per unit,
     no speculative abstraction, every fact in one place, English only;
   - feature `flow.md` matches the changed flow;
   - UI: controls from `apps/desktop/src/shared/ui` (Base UI + Tailwind), no new `.css`, no hex or `[...]` values;
   - layers: imports go down, no feature→feature, public `index.ts` only;
   - IPC: Rust type changed → bindings regenerated and schema updated in the same change;
   - errors: typed end to end, no `throw`, no message matching, no swallowed `Result`;
   - effects: resources acquired with release, no `Effect.run*` outside `app/` and tests, no
     `useEffect` data loading;
   - core loop: nothing makes the conversation wait for coaching, help or wrap-up;
   - privacy: no raw audio kept, no key or transcript in logs;
   - tests: helpers unit-tested, feature behaviour test, e2e only for flows; bug fix has a failing test first;
   - bug fix: the root cause is fixed, not a guard where the symptom surfaced, and other places with the
     same fault are fixed too;
   - blast radius: if the diff changes an IPC type, a stored format or a widely used helper, run the
     `blast-radius` skill and include its "safe because" line in the report.

   Skip rules a tool already enforces (`AGENTS.md` › Rules and what enforces them); the checks in step 3
   cover them.
3. Locally run only the fast static checks: `bun run typecheck`, `bun run check`, `bun run check:knip`,
   `bun run check:conventions`. Tests, Clippy, Effect diagnostics and e2e run in CI: push and read the
   result there (`gh pr checks`). Run one test locally only to debug a CI failure.
4. Report: what changed, checks run with results, and what still needs the physical Mac (microphone,
   Whisper, TTS, latency). Never call a roadmap feature accepted.
