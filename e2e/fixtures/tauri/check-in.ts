import type { Page } from '@playwright/test';
import type { CheckInOverview } from '@/core/ipc/bindings/CheckInOverview';
import type { SelfTalkResult } from '@/core/ipc/bindings/SelfTalkResult';
import { quietOverview } from '../../data/check-in';

type CheckInSeed = {
  overview: CheckInOverview;
  spoken: string | null;
  selfTalk: SelfTalkResult | null;
};

export class CheckInBackend {
  private overview: CheckInOverview = quietOverview;
  private spoken: string | null = null;
  private selfTalk: SelfTalkResult | null = null;

  constructor(private readonly page: Page) {}

  with(overview: CheckInOverview): this {
    this.overview = overview;
    return this;
  }

  hearing(spoken: string): this {
    this.spoken = spoken;
    return this;
  }

  findingFixes(result: SelfTalkResult): this {
    this.selfTalk = result;
    return this;
  }

  async install(): Promise<void> {
    const seed: CheckInSeed = {
      overview: this.overview,
      spoken: this.spoken,
      selfTalk: this.selfTalk,
    };
    await this.page.addInitScript((state: CheckInSeed) => {
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      let overview = state.overview;
      const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
        get_check_in_overview: () => overview,
        save_check_in_settings: (args) => {
          const settings = args.settings as CheckInOverview['settings'];
          overview = { ...overview, settings };
          return settings;
        },
        snooze_check_ins: () => null,
        finish_check_in: () => null,
        hide_check_in_panel: () => null,
        open_in_main_window: () => null,
        try_construction: (args) => {
          const used = String(args.sentence).toLowerCase().includes('turns out');
          return { used, saved: used };
        },
        self_talk_check_in: () => {
          if (state.selfTalk === null) {
            throw {
              code: 'process_failed',
              message:
                "Eva couldn't look at this one. Check that Claude Code is installed, then try again.",
            };
          }
          return state.selfTalk;
        },
      };
      if (state.spoken !== null) {
        handlers.transcribe_audio = () => ({
          text: state.spoken,
          language: 'en',
          duration_ms: 2000,
        });
      }
      internals.invoke = async (command, args = {}) => {
        const handler = handlers[command];
        if (!handler) return originalInvoke(command, args);
        harness.calls.push({ command, args });
        return handler(args);
      };
    }, seed);
  }
}
