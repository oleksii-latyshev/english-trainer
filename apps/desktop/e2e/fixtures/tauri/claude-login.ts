import type { Page } from '@playwright/test';
import type { ClaudeLogin } from '@/core/ipc';

declare global {
  interface Window {
    __ET_CLAUDE_LOGIN__: ClaudeLogin;
  }
}

export class ClaudeLoginBackend {
  private current: ClaudeLogin = { state: 'signed_in', days_left: 20 };

  constructor(private readonly page: Page) {}

  signedOut(): this {
    this.current = { state: 'signed_out', days_left: null };
    return this;
  }

  async signIn(): Promise<void> {
    await this.page.evaluate(() => {
      window.__ET_CLAUDE_LOGIN__ = { state: 'signed_in', days_left: 30 };
    });
  }

  async install(): Promise<void> {
    await this.page.addInitScript((login: ClaudeLogin) => {
      window.__ET_CLAUDE_LOGIN__ = login;
      const harness = window.__ET_HARNESS__;
      const original = window.__TAURI_INTERNALS__.invoke;
      window.__TAURI_INTERNALS__.invoke = async (command, args = {}) => {
        if (command !== 'get_claude_login') return original(command, args);
        harness.calls.push({ command, args });
        return window.__ET_CLAUDE_LOGIN__;
      };
    }, this.current);
  }
}
