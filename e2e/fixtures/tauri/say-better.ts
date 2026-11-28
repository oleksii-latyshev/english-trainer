import type { Page } from '@playwright/test';
import { type SayBetterSeed, weekendCard } from '../../data/say-better';

type Seed = {
  cards: SayBetterSeed[];
  spoken: string[];
};

export class SayBetterBackend {
  private cards: SayBetterSeed[] = [weekendCard];
  private spoken: string[] = [];
  private enabled = false;

  constructor(private readonly page: Page) {}

  withCards(cards: SayBetterSeed[]): this {
    this.enabled = true;
    this.cards = cards;
    return this;
  }

  hearing(...transcripts: string[]): this {
    this.enabled = true;
    this.spoken = transcripts;
    return this;
  }

  async install(): Promise<void> {
    if (!this.enabled) return;
    const seed: Seed = { cards: this.cards, spoken: this.spoken };
    await this.page.addInitScript((state: Seed) => {
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      const answered = new Set<string>();
      let heard = 0;

      function keyOf(card: { session_id: number; sequence: number }): string {
        return `${card.session_id}:${card.sequence}`;
      }
      function normal(text: string): string {
        return text
          .toLowerCase()
          .replace(/[^a-z0-9\s']/g, '')
          .split(/\s+/)
          .filter(Boolean)
          .join(' ');
      }
      function said(transcript: string, phrase: string): boolean {
        return ` ${normal(transcript)} `.includes(` ${normal(phrase)} `);
      }
      function due() {
        return state.cards.filter((card) => !answered.has(keyOf(card)));
      }

      const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
        get_say_better_overview: () => ({ due_count: due().length }),
        start_say_better_run: () => ({
          cards: due().map((card) => ({
            session_id: card.session_id,
            sequence: card.sequence,
            question: card.question,
            said: card.said,
          })),
        }),
        answer_say_better_card: (args) => {
          const card = due().find(
            (item) => item.session_id === args.sessionId && item.sequence === args.sequence,
          );
          if (!card) throw { code: 'invalid_request', message: 'That answer is not due.' };
          const transcript = String(args.transcript);
          const words = card.words_to_take.map((phrase) => ({
            phrase,
            said: said(transcript, phrase),
          }));
          const corrections = card.corrections.map((phrase) => ({
            phrase,
            said: said(transcript, phrase),
          }));
          const passed = [...words, ...corrections].every((check) => check.said);
          answered.add(keyOf(card));
          return {
            passed,
            left_queue: false,
            comes_back_in_days: passed ? 3 : 1,
            comparison: {
              turn_sequence: card.sequence,
              original_transcript: card.said,
              retry_transcript: transcript,
              target: card.target,
              words_to_take: words,
              corrections,
            },
          };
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
