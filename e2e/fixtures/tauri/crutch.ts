import type { Page } from '@playwright/test';
import type { CrutchCard } from '@/core/ipc/bindings/CrutchCard';

export class CrutchBackend {
  private card: CrutchCard | null = null;

  constructor(private readonly page: Page) {}

  showing(card: CrutchCard): this {
    this.card = card;
    return this;
  }

  async install(): Promise<void> {
    await this.page.addInitScript((card: CrutchCard | null) => {
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      internals.invoke = async (command, args = {}) => {
        if (command !== 'get_crutch_card') return originalInvoke(command, args);
        harness.calls.push({ command, args });
        return card;
      };
    }, this.card);
  }
}
