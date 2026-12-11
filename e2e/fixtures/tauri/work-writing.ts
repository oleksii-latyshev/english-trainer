import type { Page } from '@playwright/test';
import { workFeedback, workSituation } from '../../data/work-writing';

type Seed = {
  situation: typeof workSituation;
  feedback: typeof workFeedback;
  spoken: readonly string[];
  failChecks: number;
  checkDelayMs: number;
};

const CHECK_DELAY_MS = 800;

export class WorkWritingBackend {
  private spoken: readonly string[] = [];
  private failChecks = 0;
  private enabled = false;

  constructor(private readonly page: Page) {}

  available(): this {
    this.enabled = true;
    return this;
  }

  hearing(...transcripts: string[]): this {
    this.enabled = true;
    this.spoken = transcripts;
    return this;
  }

  failingTheFirstCheck(): this {
    this.enabled = true;
    this.failChecks = 1;
    return this;
  }

  async install(): Promise<void> {
    if (!this.enabled) return;
    const seed: Seed = {
      situation: workSituation,
      feedback: workFeedback,
      spoken: this.spoken,
      failChecks: this.failChecks,
      checkDelayMs: CHECK_DELAY_MS,
    };
    await this.page.addInitScript((state: Seed) => {
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      let heard = 0;
      let failures = state.failChecks;

      function normal(text: string): string {
        return text.toLowerCase().replace(/[^a-z0-9\s']/g, '');
      }
      function wordsOf(text: string): string[] {
        return normal(text).split(/\s+/).filter(Boolean);
      }

      const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
        get_work_situation: () => state.situation,
        check_work_message: async () => {
          await new Promise((resolve) => setTimeout(resolve, state.checkDelayMs));
          if (failures > 0) {
            failures -= 1;
            throw {
              code: 'unavailable',
              message:
                'Could not check your message right now. Your draft is kept. Please try again.',
            };
          }
          return state.feedback;
        },
        check_work_spoken_part: (args) => {
          const heardWords = new Set(wordsOf(String(args.transcript)));
          const words = String(args.part)
            .split(/\s+/)
            .filter((word) => wordsOf(word).length > 0)
            .map((word) => ({
              text: word.replace(/^[^A-Za-z0-9]+|[^A-Za-z0-9]+$/g, ''),
              said: heardWords.has(wordsOf(word).join('')),
            }));
          return { words, all_said: words.every((word) => word.said) };
        },
        transcribe_audio: () => {
          const text = state.spoken[Math.min(heard, state.spoken.length - 1)] ?? '';
          heard += 1;
          return { text, language: 'en', duration_ms: 2000 };
        },
      };
      internals.invoke = async (command, args = {}) => {
        const handler = handlers[command];
        if (!handler) return originalInvoke(command, args);
        harness.calls.push({ command, args });
        return handler(args);
      };
    }, seed);
  }
}
