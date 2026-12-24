import type { Page } from '@playwright/test';
import type { SelfFixSeed } from '../../data/self-fix';

export class SelfFixBackend {
  private seed: SelfFixSeed | null = null;

  constructor(private readonly page: Page) {}

  offering(seed: SelfFixSeed): this {
    this.seed = seed;
    return this;
  }

  async install(): Promise<void> {
    await this.page.addInitScript((state: SelfFixSeed | null) => {
      type Stored = { passed: boolean; shown: boolean; answer: string; typed: boolean };
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      let stored: Stored | null = null;

      const { normal, diff, flagged } = window.__ET_TEXT__;
      function prompt(seed: SelfFixSeed) {
        return {
          mistake_id: seed.mistake_id,
          question: '',
          context: seed.context,
          said_words: flagged(seed.said, seed.corrected),
          hint_kind: seed.hint.kind,
          hint_label: seed.hint.label,
          hint_line: seed.hint.line,
          prefill: seed.said,
        };
      }
      function result(seed: SelfFixSeed, entry: Stored) {
        let note = 'Not quite — here is the version to keep.';
        if (entry.passed) note = 'You fixed it yourself.';
        else if (entry.shown) note = 'Here is the version to keep.';
        return {
          passed: entry.passed,
          shown: entry.shown,
          note,
          keep: seed.corrected,
          typed: entry.typed && !entry.passed ? diff(entry.answer, seed.corrected) : null,
          explanation: seed.explanation,
          contrast: seed.contrast,
          new_step: entry.passed ? seed.next_step : null,
        };
      }
      function view(seed: SelfFixSeed) {
        return { prompt: prompt(seed), result: stored ? result(seed, stored) : null };
      }
      function answer(seed: SelfFixSeed, args: Record<string, unknown>) {
        if (stored === null) {
          const text = typeof args.answer === 'string' ? args.answer : null;
          const spoken = args.input === 'spoken';
          const given = normal(text ?? '').join(' ');
          const wanted = normal(seed.corrected).join(' ');
          stored = {
            passed: text !== null && (spoken ? given.includes(wanted) : given === wanted),
            shown: text === null,
            answer: text ?? '',
            typed: text !== null && !spoken,
          };
          window.__ET_MISTAKES__?.emit();
        }
        return view(seed);
      }
      internals.invoke = async (command, args = {}) => {
        if (command !== 'get_debrief_self_fix' && command !== 'answer_debrief_self_fix') {
          return originalInvoke(command, args);
        }
        harness.calls.push({ command, args });
        if (state === null || Number(args.sequence) !== state.sequence) return null;
        return command === 'get_debrief_self_fix' ? view(state) : answer(state, args);
      };
    }, this.seed);
  }
}
