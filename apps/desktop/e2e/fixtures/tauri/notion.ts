import type { Page } from '@playwright/test';
import type { NotionStatus } from '@/core/ipc';

export class NotionBackend {
  constructor(private readonly page: Page) {}

  async install(): Promise<void> {
    await this.page.addInitScript(() => {
      const disconnected: NotionStatus = {
        connected: false,
        folder_title: null,
        workspace_name: null,
        last_synced_at_ms: null,
        last_error: null,
        is_syncing: false,
      };
      let status = disconnected;
      const harness = window.__ET_HARNESS__;
      const original = window.__TAURI_INTERNALS__.invoke;
      window.__TAURI_INTERNALS__.invoke = async (command, args = {}) => {
        const answers: Record<string, () => unknown> = {
          get_notion_status: () => status,
          connect_notion: () => {
            if (Reflect.get(args, 'token') === 'wrong-token') {
              throw { code: 'unauthorized', message: 'The Notion token no longer works.' };
            }
            status = {
              ...disconnected,
              connected: true,
              folder_title: 'English',
              workspace_name: 'My workspace',
            };
            return null;
          },
          disconnect_notion: () => {
            status = disconnected;
            return null;
          },
          sync_notion_now: () => null,
        };
        const answer = answers[command];
        if (!answer) return original(command, args);
        harness.calls.push({ command, args });
        return answer();
      };
    });
  }
}
