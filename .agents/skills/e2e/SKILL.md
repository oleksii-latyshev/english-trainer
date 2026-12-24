---
name: e2e
description: Write or change a Playwright end-to-end test for English Trainer using page objects, component objects and fixtures. Use when adding e2e coverage for a user flow or editing files under apps/desktop/e2e/.
---

# E2E test

Rules and layout: `docs/engineering/TESTING.md` §3. In short:

- The spec (`apps/desktop/e2e/specs/<flow>.e2e.ts`) contains only setup through fixtures, user intent and
  `expect`s. No raw selectors, no `new SomePage(page)`, no `waitForTimeout`.
- Page objects (`apps/desktop/e2e/pages/<screen>-page.ts`) own one screen; reusable widgets are component objects
  (`apps/desktop/e2e/components/<widget>.ts`) composed into pages. Split when a class passes ~150 lines.
- Fake backend controllers per area under `apps/desktop/e2e/fixtures/tauri/`, typed against
  `apps/desktop/src/core/ipc/bindings`; scenario setup reads like the spec (`tauri.review.withDuePhrase()`).
- Locate by role, label and visible English text only.
- Cover the flow and its failure path; leave details to unit and behaviour tests.

CI runs the suite on every PR. Run one spec locally only to debug a CI failure:
`bun run test:e2e e2e/specs/<flow>.e2e.ts` (set `E2E_PORT` to a free port when another worktree is
testing; default 1431), and read the trace before changing code
(`bun run --cwd apps/desktop playwright show-trace test-results/<dir>/trace.zip`).
