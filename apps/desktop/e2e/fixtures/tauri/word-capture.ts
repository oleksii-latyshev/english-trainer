import type { Page } from '@playwright/test';
import type { PhraseCardRecord } from '@/core/ipc';
import type { WordCapture } from '@/core/ipc/bindings/WordCapture';
import type { WordCaptureOverview } from '@/core/ipc/bindings/WordCaptureOverview';
import { captureOff } from '../../data/word-capture';

declare global {
  interface Window {
    __ET_WORD_CAPTURE__: WordCapture | null;
  }
}

type WordCaptureSeed = {
  capture: WordCapture | null;
  overview: WordCaptureOverview;
  saved: string[];
  failNextSave: boolean;
};

export class WordCaptureBackend {
  private seed: WordCaptureSeed = {
    capture: null,
    overview: captureOff,
    saved: [],
    failNextSave: false,
  };

  constructor(private readonly page: Page) {}

  selecting(capture: WordCapture): this {
    this.seed = { ...this.seed, capture };
    return this;
  }

  alreadySaved(phrase: string): this {
    this.seed = { ...this.seed, saved: [...this.seed.saved, phrase] };
    return this;
  }

  failingNextSave(): this {
    this.seed = { ...this.seed, failNextSave: true };
    return this;
  }

  async capture(capture: WordCapture): Promise<void> {
    await this.page.evaluate((next) => {
      window.__ET_WORD_CAPTURE__ = next;
      window.dispatchEvent(new Event('focus'));
    }, capture);
  }

  async install(): Promise<void> {
    await this.page.addInitScript((state: WordCaptureSeed) => {
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      window.__ET_WORD_CAPTURE__ = state.capture;
      let overview = state.overview;
      let failNextSave = state.failNextSave;
      const saved = new Set(state.saved);
      function card(phrase: string, meaning: string): PhraseCardRecord {
        const now = Date.now();
        return {
          id: 70,
          phrase,
          kind: 'phrase',
          normalized_phrase: phrase.toLowerCase(),
          meaning_or_note: meaning,
          session_id: null,
          sequence: null,
          created_at: now,
          last_reviewed_at: null,
          next_review_at: now + 24 * 60 * 60 * 1000,
          interval_days: 1,
          ease_factor: 2.5,
          status: 'learning',
          is_due: false,
          times_used_on_own: 0,
          origins: [],
          translation: null,
        };
      }
      const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
        get_word_capture_overview: () => overview,
        save_word_capture_settings: (args) => {
          const settings = args.settings as WordCaptureOverview['settings'];
          overview = { ...overview, settings };
          return overview;
        },
        request_word_capture_access: () => null,
        current_word_capture: () => window.__ET_WORD_CAPTURE__,
        hide_word_capture_panel: () => null,
        save_captured_word: (args) => {
          if (failNextSave) {
            failNextSave = false;
            throw { code: 'database_error', message: 'Could not save the phrase. Please retry.' };
          }
          const phrase = String(args.phrase);
          const already = saved.has(phrase);
          saved.add(phrase);
          return { card: card(phrase, String(args.meaning)), already_saved: already };
        },
      };
      internals.invoke = async (command, args = {}) => {
        const handler = handlers[command];
        if (!handler) return originalInvoke(command, args);
        harness.calls.push({ command, args });
        return handler(args);
      };
    }, this.seed);
  }
}
