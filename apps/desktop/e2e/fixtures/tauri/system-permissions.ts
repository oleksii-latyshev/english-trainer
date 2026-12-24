import type { Page } from '@playwright/test';
import type { SystemPermissions } from '@/core/ipc';

export class SystemPermissionsBackend {
  private current: SystemPermissions = {
    microphone: 'allowed',
    notifications: 'not_asked',
    focus: 'not_asked',
    accessibility: 'not_allowed',
  };

  constructor(private readonly page: Page) {}

  async install(): Promise<void> {
    await this.page.addInitScript((permissions: SystemPermissions) => {
      const harness = window.__ET_HARNESS__;
      const original = window.__TAURI_INTERNALS__.invoke;
      window.__TAURI_INTERNALS__.invoke = async (command, args = {}) => {
        if (command !== 'get_system_permissions') return original(command, args);
        harness.calls.push({ command, args });
        return permissions;
      };
    }, this.current);
  }
}
