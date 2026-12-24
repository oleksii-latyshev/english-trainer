import type { Page } from '@playwright/test';
import type {
  NativeLanguageSettings,
  TextExplanation,
  TextTranslation,
  TranslationStatus,
} from '@/core/ipc';
import type { TranslationLanguage } from '@/core/translation-settings';

declare global {
  interface Window {
    __ET_TRANSLATION_DONE__: number;
  }
}

export type TranslationOptions = {
  nativeLanguage?: TranslationLanguage;
  needsDownload?: boolean;
  failNextTranslation?: boolean;
  delayedWord?: string;
  statusError?: boolean;
  failNextExplanation?: boolean;
};

export async function installTranslation(
  page: Page,
  options: TranslationOptions = {},
): Promise<void> {
  await page.addInitScript((seed: TranslationOptions) => {
    const original = window.__TAURI_INTERNALS__.invoke;
    const languages = [
      'ru',
      'uk',
      'de',
      'fr',
      'es',
      'it',
      'pt',
      'ja',
      'ko',
      'zh-Hans',
      'ar',
    ] as const;
    const stored = window.localStorage.getItem('e2e_native_language');
    let nativeLanguage: TranslationLanguage =
      languages.find((code) => code === stored) ?? seed.nativeLanguage ?? 'ru';
    window.__ET_TRANSLATION_DONE__ = 0;
    let needsDownload = seed.needsDownload ?? false;
    let failNext = seed.failNextTranslation ?? false;
    let failExplanation = seed.failNextExplanation ?? false;
    function stringField(value: unknown, field: string): string {
      if (typeof value !== 'object' || value === null)
        throw new Error('Invalid translation request.');
      const text: unknown = Reflect.get(value, field);
      if (typeof text !== 'string') throw new Error('Invalid translation request.');
      return text;
    }
    const status = (): TranslationStatus => ({
      native_language: nativeLanguage,
      status: needsDownload ? 'download_required' : 'installed',
      message: needsDownload
        ? 'Prepare languages on this Mac, then retry.'
        : 'Translation languages are ready on this Mac.',
    });
    function save(args: Record<string, unknown>): NativeLanguageSettings {
      const saved = stringField(args.settings, 'native_language');
      const language = languages.find((code) => code === saved);
      if (!language) throw new Error('Invalid native language fixture request.');
      nativeLanguage = language;
      window.localStorage.setItem('e2e_native_language', nativeLanguage);
      return { native_language: nativeLanguage };
    }
    async function translate(args: Record<string, unknown>): Promise<TextTranslation> {
      if (needsDownload)
        throw { code: 'download_required', message: 'Prepare languages on this Mac, then retry.' };
      if (failNext) {
        failNext = false;
        throw { code: 'process_failed', message: 'Translation could not finish. Retry this word.' };
      }
      const text = stringField(args.request, 'text');
      if (text === seed.delayedWord)
        await new Promise<void>((resolve) => window.setTimeout(resolve, 800));
      window.__ET_TRANSLATION_DONE__ += 1;
      return {
        text,
        native_language: nativeLanguage,
        translation: nativeLanguage === 'ru' ? `Перевод: ${text}` : `Meaning: ${text}`,
      };
    }
    function explain(args: Record<string, unknown>): TextExplanation {
      const text = stringField(args.request, 'text');
      if (failExplanation) {
        failExplanation = false;
        throw {
          code: 'unavailable',
          message: 'Apple could not explain this phrase. Retry for an English explanation.',
        };
      }
      return {
        text,
        english_explanation: `A simple English explanation of ${text}.`,
        example: `Here is ${text} in a new sentence.`,
      };
    }
    const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
      get_speech_settings: () => ({
        model_file: '',
        keep_raw_audio: false,
        live_transcript: false,
      }),
      get_speech_engine_status: () => ({
        server: 'not_running',
        failure: null,
        is_live_transcript_available: false,
      }),
      list_speech_models: () => ({ models: [], override_path: null }),
      get_speech_check: () => ({ sentences: [], results: { runs: [] } }),
      get_glossary: () => [],
      get_kept_recordings: () => ({ count: 0, size_bytes: 0 }),
      get_setup_diagnostics: () => {
        const missing = {
          status: 'missing',
          path: null,
          message: 'Not installed in browser tests.',
        };
        return {
          whisper_cli: missing,
          whisper_model: missing,
          whisper_server: missing,
          whisper_backend: null,
          claude_cli: missing,
          database_path: 'browser-fixture',
        };
      },
      get_api_usage: () => ({
        day: '2026-10-09',
        gemini: { models: [], last_limit: null, resets_at_ms: 1_800_000_000_000 },
        antigravity: { requests_today: 0, last_quota_error: null },
      }),
      get_translation_settings: () => ({ native_language: nativeLanguage }),
      save_translation_settings: save,
      get_translation_status: () => {
        if (seed.statusError)
          throw {
            code: 'unavailable',
            message: 'Translation availability could not be checked. Retry.',
          };
        return status();
      },
      prepare_translation_languages: () => {
        needsDownload = false;
        return status();
      },
      translate_text: translate,
      explain_text: explain,
    };
    window.__TAURI_INTERNALS__.invoke = async (command, args = {}) => {
      const handler = handlers[command];
      if (!handler) return original(command, args);
      window.__ET_HARNESS__.calls.push({ command, args });
      return handler(args);
    };
  }, options);
}

export class TranslationBackend {
  private options: TranslationOptions = {};

  constructor(private readonly page: Page) {}

  needingLanguageDownload(): this {
    this.options = { ...this.options, needsDownload: true };
    return this;
  }

  failingNextTranslation(): this {
    this.options = { ...this.options, failNextTranslation: true };
    return this;
  }

  delayingWord(word: string): this {
    this.options = { ...this.options, delayedWord: word };
    return this;
  }

  failingStatusCheck(): this {
    this.options = { ...this.options, statusError: true };
    return this;
  }

  failingNextExplanation(): this {
    this.options = { ...this.options, failNextExplanation: true };
    return this;
  }

  get seed(): TranslationOptions {
    return this.options;
  }

  completedLookups(): Promise<number> {
    return this.page.evaluate(() => window.__ET_TRANSLATION_DONE__);
  }
}
