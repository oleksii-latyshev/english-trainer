import type { Page } from '@playwright/test';
import { type RehearseSeed, rehearseCards } from '../../data/rehearse';

type Seed = { cards: RehearseSeed[]; spoken: string[] };

export class RehearseBackend {
  private cards: RehearseSeed[] = rehearseCards;
  private spoken: string[] = [];
  private enabled = false;

  constructor(private readonly page: Page) {}

  withCards(cards: RehearseSeed[] = rehearseCards): this {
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
    if (!this.enabled) {
      await this.page.addInitScript(() => {
        const internals = window.__TAURI_INTERNALS__;
        const originalInvoke = internals.invoke;
        internals.invoke = async (command, args = {}) =>
          command === 'start_rehearsal' ? { cards: [] } : originalInvoke(command, args);
      });
      return;
    }
    const seed: Seed = { cards: this.cards, spoken: this.spoken };
    await this.page.addInitScript((state: Seed) => {
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      let heard = 0;

      function isRehearsing(): boolean {
        return document.querySelector('h1')?.textContent === 'Rehearse';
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

      const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
        start_rehearsal: () => {
          return { cards: state.cards };
        },
        answer_rehearsal: (args) => {
          const card = state.cards.find(
            (item) => item.session_id === args.sessionId && item.sequence === args.sequence,
          );
          if (!card) throw { code: 'invalid_request', message: 'That answer cannot be rehearsed.' };
          const transcript = String(args.transcript);
          const words = card.phrases.map((phrase) => ({
            phrase,
            said: said(transcript, phrase),
          }));
          const passed = words.every((check) => check.said);
          const countsAsRecall = args.pass === 3 && args.peeked === false && passed;
          return {
            passed,
            comes_back_in_days: countsAsRecall ? 3 : null,
            comparison: {
              turn_sequence: card.sequence,
              original_transcript: card.said,
              retry_transcript: transcript,
              target: card.better,
              words_to_take: words,
              corrections: [],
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
        if (!handler || (command === 'transcribe_audio' && !isRehearsing())) {
          return originalInvoke(command, args);
        }
        harness.calls.push({ command, args });
        return handler(args);
      };
    }, seed);
  }
}
