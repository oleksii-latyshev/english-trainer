import type { Page } from '@playwright/test';
import { retellOutcome, retellPrompt, retellTranscripts } from '../../data/retell';

type RetellSeed = {
  transcripts: readonly string[];
  prompt: string;
  outcome: typeof retellOutcome;
};

export class RetellBackend {
  private transcripts: readonly string[] = retellTranscripts;
  private enabled = false;

  constructor(private readonly page: Page) {}

  withTranscripts(transcripts: readonly string[]): this {
    this.enabled = true;
    this.transcripts = transcripts;
    return this;
  }

  available(): this {
    this.enabled = true;
    return this;
  }

  async install(): Promise<void> {
    if (!this.enabled) return;
    const seed: RetellSeed = {
      transcripts: this.transcripts,
      prompt: retellPrompt,
      outcome: retellOutcome,
    };
    await this.page.addInitScript((state: RetellSeed) => {
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      let heard = 0;
      const handlers: Record<string, () => unknown> = {
        get_retell_prompt: () => ({ text: state.prompt, source: { kind: 'profile' } }),
        finish_retelling: () => state.outcome,
        review_retell_round: () => null,
        transcribe_audio: () => {
          const text = state.transcripts[Math.min(heard, state.transcripts.length - 1)];
          heard += 1;
          return { text, language: 'en', duration_ms: 2000 };
        },
      };
      internals.invoke = async (command, args = {}) => {
        const handler = handlers[command];
        if (!handler) return originalInvoke(command, args);
        harness.calls.push({ command, args });
        return handler();
      };
    }, seed);
  }
}
