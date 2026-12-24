import type { Locator, Page } from '@playwright/test';

export class VoiceDownload {
  readonly title: Locator;
  readonly download: Locator;
  readonly cancel: Locator;
  readonly progress: Locator;
  readonly ready: Locator;
  readonly failure: Locator;

  constructor(private readonly page: Page) {
    this.title = page.getByText(/^Download Eva's natural voice \(~\d+ MB\)$/);
    this.download = page.getByRole('button', { name: "Download Eva's natural voice" });
    this.cancel = page.getByRole('button', { name: 'Cancel the voice download' });
    this.progress = page.getByRole('progressbar', { name: 'Natural voice download' });
    this.ready = page.getByText("Eva's natural voice is downloaded.");
    this.failure = page.getByRole('alert').filter({ hasText: 'downloaded voice' });
  }

  async finish(): Promise<void> {
    await this.page.evaluate(() => window.__ET_VOICE_MODEL__?.finish());
  }
}
