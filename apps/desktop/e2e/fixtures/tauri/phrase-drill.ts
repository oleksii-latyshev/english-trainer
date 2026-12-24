import type { Page } from '@playwright/test';
import { DRILL_SESSION_ID, type DrillSeed, drillItems } from '../../data/phrase-drill';

type Mode = 'empty' | 'ready' | 'preparing' | 'failed';

type Seed = {
  mode: Mode;
  items: DrillSeed[];
  spoken: string[];
  sessionId: number;
  translates: boolean;
};

declare global {
  interface Window {
    __ET_PHRASE_DRILL__: { land(): void };
  }
}

export class PhraseDrillBackend {
  private mode: Mode = 'empty';
  private items: DrillSeed[] = drillItems;
  private spoken: string[] = [];
  private translates = true;

  constructor(private readonly page: Page) {}

  withDrill(items: DrillSeed[] = drillItems): this {
    this.mode = 'ready';
    this.items = items;
    return this;
  }

  preparing(): this {
    this.mode = 'preparing';
    return this;
  }

  failing(): this {
    this.mode = 'failed';
    return this;
  }

  untranslated(): this {
    this.translates = false;
    return this;
  }

  hearing(...transcripts: string[]): this {
    this.spoken = transcripts;
    return this;
  }

  async land(): Promise<void> {
    await this.page.evaluate(() => window.__ET_PHRASE_DRILL__.land());
  }

  async install(): Promise<void> {
    const seed: Seed = {
      mode: this.mode,
      items: this.items,
      spoken: this.spoken,
      sessionId: DRILL_SESSION_ID,
      translates: this.translates,
    };
    await this.page.addInitScript((state: Seed) => {
      type Step = 'learn' | 'fill' | 'say';
      type Attempt = { item: number; step: Step; try_number: number; passed: boolean };
      type Next = { item: number; step: Step; try_number: number };

      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      const originalTransform = internals.transformCallback;
      const listeners = new Map<number, (payload: unknown) => void>();
      internals.transformCallback = (callback, once) => {
        const id = originalTransform(callback, once);
        listeners.set(id, callback);
        return id;
      };
      let mode = state.mode;
      let heard = 0;
      const attempts: Attempt[] = [];

      function isRehearsing(): boolean {
        return document.querySelector('h1')?.textContent === 'Rehearse';
      }
      function words(text: string): string[] {
        return text
          .toLowerCase()
          .replace(/[^a-z0-9\s']/g, '')
          .split(/\s+/)
          .filter(Boolean);
      }
      function plan(): Next[] {
        const steps: Next[] = [];
        state.items.forEach((_, item) => {
          for (const step of ['learn', 'fill', 'say'] as const) {
            steps.push({ item, step, try_number: 1 });
          }
        });
        const missed = steps.filter((step) =>
          attempts.some(
            (attempt) =>
              attempt.item === step.item &&
              attempt.step === step.step &&
              attempt.try_number === 1 &&
              !attempt.passed,
          ),
        );
        for (const step of missed) steps.push({ ...step, try_number: 2 });
        return steps;
      }
      function next(): Next | null {
        return (
          plan().find(
            (step) =>
              !attempts.some(
                (attempt) =>
                  attempt.item === step.item &&
                  attempt.step === step.step &&
                  attempt.try_number === step.try_number,
              ),
          ) ?? null
        );
      }
      function firstTry(item: number): boolean | null {
        const tries = attempts.filter(
          (attempt) =>
            attempt.item === item && attempt.try_number === 1 && attempt.step !== 'learn',
        );
        if (tries.length < 2) return null;
        return tries.every((attempt) => attempt.passed);
      }
      function view() {
        if (mode === 'empty') {
          return { session_id: null, state: 'empty', items: [], attempts: [], next: null };
        }
        if (mode !== 'ready') {
          return { session_id: state.sessionId, state: mode, items: [], attempts: [], next: null };
        }
        return {
          session_id: state.sessionId,
          state: 'ready',
          items: state.items.map((item, index) => ({
            key: item.key,
            phrase: item.phrase,
            said: item.said,
            meaning: item.meaning,
            when: item.when,
            not_when: item.not_when,
            examples: item.examples,
            gap_before: item.gap_before,
            gap_after: item.gap_after,
            question: item.question,
            first_try: firstTry(index),
          })),
          attempts: attempts.map((attempt) => ({ ...attempt })),
          next: next(),
        };
      }
      function diff(typed: string, expected: string) {
        const given = words(typed);
        const wanted = words(expected);
        const result = wanted.map((text) => ({
          text,
          mark: given.includes(text) ? 'kept' : 'missing',
        }));
        for (const text of given) {
          if (!wanted.includes(text)) result.push({ text, mark: 'wrong' });
        }
        return result;
      }
      function sayWords(transcript: string, item: DrillSeed) {
        const heardWords = words(transcript);
        return item.phrase.split(' ').map((text, index) => ({
          text,
          said: item.forms.some((form) => {
            const word = form.split(' ')[index];
            return word !== undefined && heardWords.includes(word);
          }),
        }));
      }
      function emit(): void {
        for (const callback of listeners.values()) {
          callback({
            event: 'phrase-drills-updated',
            id: 1,
            payload: { session_id: state.sessionId, state: 'ready' },
          });
        }
      }
      window.__ET_PHRASE_DRILL__ = {
        land: () => {
          mode = 'ready';
          emit();
        },
      };

      function answer(args: Record<string, unknown>) {
        const expectedStep = next();
        const item = state.items[Number(args.item)];
        if (
          mode !== 'ready' ||
          !expectedStep ||
          !item ||
          expectedStep.item !== args.item ||
          expectedStep.step !== args.step ||
          expectedStep.try_number !== args.tryNumber
        ) {
          throw { code: 'invalid_request', message: 'That step is not next.' };
        }
        const text = String(args.answer);
        let passed = true;
        let result = {
          diff: [] as { text: string; mark: string }[],
          words: [] as { text: string; said: boolean }[],
          heard: null as string | null,
          expected: null as string | null,
        };
        if (args.step === 'fill') {
          const marks = diff(text, item.gap_answer);
          passed = marks.every((word) => word.mark === 'kept');
          result = { ...result, diff: marks, expected: item.gap_answer };
        }
        if (args.step === 'say') {
          const checked = sayWords(text, item);
          passed = checked.every((word) => word.said);
          result = { ...result, words: checked, heard: text, expected: item.phrase };
        }
        attempts.push({
          item: expectedStep.item,
          step: expectedStep.step,
          try_number: expectedStep.try_number,
          passed,
        });
        return {
          passed,
          ...result,
          comes_back: !passed && expectedStep.try_number === 1,
          next: next(),
        };
      }

      const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
        start_phrase_drill: view,
        answer_phrase_drill: answer,
        retry_phrase_drill: () => {
          mode = 'ready';
          return view();
        },
        translate_phrase_drill_item: (args) => {
          const phrase = state.items[Number(args.item)]?.phrase;
          if (!state.translates || phrase === undefined) {
            throw { code: 'unavailable', message: 'Translation is not available.' };
          }
          return { native_language: 'ru', translation: `Перевод: ${phrase}` };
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
