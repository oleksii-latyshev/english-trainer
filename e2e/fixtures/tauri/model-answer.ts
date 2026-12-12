import type { Page } from '@playwright/test';
import {
  type AnswerGapSeed,
  modelAnswerGaps,
  modelAnswerPhrases,
  modelAnswerQuestion,
  modelAnswerSentences,
} from '../../data/model-answer';

type Condition = 'none' | 'preparing' | 'ready' | 'failed';

type Seed = {
  condition: Condition;
  failure: string | null;
  question: string;
  sentences: readonly string[];
  phrases: readonly string[];
  gaps: readonly AnswerGapSeed[];
};

export class ModelAnswerBackend {
  private condition: Condition | null = null;
  private failure: string | null = null;

  ready(): this {
    this.condition = 'ready';
    return this;
  }

  stillWriting(): this {
    this.condition = 'preparing';
    return this;
  }

  failedWith(failure: string): this {
    this.condition = 'failed';
    this.failure = failure;
    return this;
  }

  async install(): Promise<void> {
    if (this.condition === null) return;
    const seed: Seed = {
      condition: this.condition,
      failure: this.failure,
      question: modelAnswerQuestion,
      sentences: modelAnswerSentences,
      phrases: modelAnswerPhrases,
      gaps: modelAnswerGaps,
    };
    await this.page.addInitScript((state: Seed) => {
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      const caught = new Set<number>();
      const shadowed = new Set<number>();

      function refuse(message: string): never {
        throw { code: 'invalid_request', message };
      }
      function plain(text: string): string[] {
        return text
          .toLowerCase()
          .replace(/[^a-z0-9' ]/g, ' ')
          .split(/\s+/)
          .filter((word) => word !== '');
      }
      function withoutArticles(text: string): string {
        return plain(text)
          .filter((word) => !['a', 'an', 'the'].includes(word))
          .join(' ');
      }
      function view() {
        const isReady = state.condition === 'ready';
        return {
          status: state.condition,
          question: state.condition === 'none' ? null : state.question,
          sentences: isReady ? state.sentences : [],
          phrases_in_it: isReady ? state.phrases : [],
          failure: state.condition === 'failed' ? state.failure : null,
          shadowed: shadowed.size,
          gaps: isReady
            ? state.gaps.map(({ sentence, before, after, phrase }) => ({
                sentence,
                before,
                after,
                phrase,
              }))
            : [],
          caught: caught.size,
        };
      }
      function checkGap(args: Record<string, unknown>) {
        const gap = state.gaps[Number(args.index)];
        if (!gap) refuse('That gap is no longer available.');
        const correct = withoutArticles(String(args.typed)) === withoutArticles(gap.answer);
        if (correct) caught.add(Number(args.index));
        return { correct, answer: gap.answer };
      }
      function checkTake(args: Record<string, unknown>) {
        const index = Number(args.index);
        const sentence = state.sentences[index];
        if (sentence === undefined) refuse('That sentence is no longer available.');
        const heardWords = new Set(plain(String(args.transcript)));
        const words = sentence
          .split(/\s+/)
          .filter((word) => plain(word).length > 0)
          .map((word) => ({
            text: word.replace(/^[^A-Za-z0-9]+|[^A-Za-z0-9]+$/g, ''),
            heard: plain(word).every((part) => heardWords.has(part)),
          }));
        shadowed.add(index);
        return {
          words,
          heard: words.filter((word) => word.heard).length,
          total: words.length,
        };
      }
      const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
        get_model_answer: view,
        prepare_model_answer: view,
        check_phrase_gap: checkGap,
        check_shadow_take: checkTake,
      };
      internals.invoke = async (command, args = {}) => {
        const handler = handlers[command];
        if (!handler) return originalInvoke(command, args);
        harness.calls.push({ command, args });
        return handler(args);
      };
    }, seed);
  }

  constructor(private readonly page: Page) {}
}
