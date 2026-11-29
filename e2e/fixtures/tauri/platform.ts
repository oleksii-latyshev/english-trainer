import type { Page } from '@playwright/test';
import type { Platform } from '@/core/ipc';

export class PlatformBackend {
  private current: Platform = 'macos';

  constructor(private readonly page: Page) {}

  windows(): void {
    this.current = 'windows';
  }

  async install(): Promise<void> {
    await this.page.addInitScript((platform: Platform) => {
      const internals = window.__TAURI_INTERNALS__;
      const original = internals.invoke;
      internals.invoke = async (command, args = {}) =>
        command === 'get_platform' ? platform : original(command, args);
    }, this.current);
  }
}
