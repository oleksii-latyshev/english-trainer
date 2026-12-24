import type { Page } from '@playwright/test';

type VoiceModelSeed = { notDownloaded: boolean; failNextDownload: boolean };

declare global {
  interface Window {
    __ET_VOICE_MODEL__?: { finish(): void };
  }
}

async function installVoiceModel(page: Page, seed: VoiceModelSeed) {
  await page.addInitScript((options) => {
    const internals = window.__TAURI_INTERNALS__;
    const original = internals.invoke;
    const MODEL_BYTES = 128_774_318;
    let isInstalled = !options.notDownloaded;
    let failNextDownload = options.failNextDownload;
    let release: ((outcome: 'finish' | 'cancel') => void) | undefined;
    const callbacks = new Map<number, (event: unknown) => void>();
    const register = internals.transformCallback;
    internals.transformCallback = (callback, once) => {
      const id = register(callback, once);
      callbacks.set(id, callback);
      return id;
    };
    function offer() {
      return { size_bytes: MODEL_BYTES, is_installed: isInstalled };
    }
    function channelOf(value: unknown): ((event: unknown) => void) | undefined {
      if (typeof value !== 'object' || value === null) return undefined;
      const id: unknown = Reflect.get(value, 'id');
      return typeof id === 'number' ? callbacks.get(id) : undefined;
    }
    async function download(args: Record<string, unknown>) {
      const report = channelOf(args.on_progress);
      report?.({ index: 0, message: { downloaded_bytes: 0, total_bytes: MODEL_BYTES } });
      if (failNextDownload) {
        failNextDownload = false;
        throw {
          code: 'process_failed',
          message:
            'The downloaded voice did not match its checksum and was discarded. Please try again.',
        };
      }
      report?.({
        index: 1,
        message: { downloaded_bytes: MODEL_BYTES / 2, total_bytes: MODEL_BYTES },
      });
      const outcome = await new Promise<'finish' | 'cancel'>((resolve) => {
        release = resolve;
      });
      if (outcome === 'cancel') {
        throw { code: 'cancelled', message: 'The voice download was cancelled.' };
      }
      isInstalled = true;
      return offer();
    }
    window.__ET_VOICE_MODEL__ = { finish: () => release?.('finish') };
    const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
      get_voice_model_offer: offer,
      download_voice_model: download,
      cancel_voice_model_download: () => release?.('cancel'),
    };
    internals.invoke = async (command, args = {}) => {
      if (command === 'prewarm_natural_voice' && !isInstalled) {
        window.__ET_HARNESS__.calls.push({ command, args });
        return false;
      }
      const handler = handlers[command];
      if (!handler) return original(command, args);
      window.__ET_HARNESS__.calls.push({ command, args });
      return handler(args);
    };
  }, seed);
}

export class VoiceModelBackend {
  private enabled = false;
  private seed: VoiceModelSeed = { notDownloaded: false, failNextDownload: false };

  constructor(private readonly page: Page) {}

  notDownloaded(): this {
    return this.configure({ notDownloaded: true });
  }

  failingNextDownload(): this {
    return this.configure({ failNextDownload: true });
  }

  async install(): Promise<void> {
    if (this.enabled) await installVoiceModel(this.page, this.seed);
  }

  async finishDownload(): Promise<void> {
    await this.page.evaluate(() => window.__ET_VOICE_MODEL__?.finish());
  }

  private configure(change: Partial<VoiceModelSeed>): this {
    this.enabled = true;
    this.seed = { ...this.seed, ...change };
    return this;
  }
}
