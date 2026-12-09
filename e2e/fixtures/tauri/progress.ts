import type { Page } from '@playwright/test';
import { emptyProgress, type ProgressSeed } from '../../data/progress';

export class ProgressBackend {
  private seed: ProgressSeed = emptyProgress;

  constructor(private readonly page: Page) {}

  with(seed: ProgressSeed): this {
    this.seed = seed;
    return this;
  }

  async install(): Promise<void> {
    await this.page.addInitScript((progress: ProgressSeed) => {
      const internals = window.__TAURI_INTERNALS__;
      const invoke = internals.invoke;
      let current = progress;
      internals.invoke = async (command, args = {}) => {
        if (command === 'set_pace_target') {
          window.__ET_HARNESS__.calls.push({ command, args });
          const target = Number(args.wordsPerMinute);
          const { recent } = current.pace;
          current = {
            ...current,
            pace: { ...current.pace, target, is_below_target: recent !== null && recent < target },
          };
          return null;
        }
        if (command !== 'get_progress') return invoke(command, args);
        window.__ET_HARNESS__.calls.push({ command, args });
        return current;
      };
    }, this.seed);
  }
}
