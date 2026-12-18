import type { Page } from '@playwright/test';
import type { CheckInOverview } from '@/core/ipc/bindings/CheckInOverview';
import type { SayItPrompt } from '@/core/ipc/bindings/SayItPrompt';
import type { SelfTalkResult } from '@/core/ipc/bindings/SelfTalkResult';
import { quietOverview } from '../../data/check-in';

type CheckInSeed = {
  overview: CheckInOverview;
  spoken: string | null;
  selfTalk: SelfTalkResult | null;
  sayIt: SayItPrompt[];
};

export class CheckInBackend {
  private overview: CheckInOverview = quietOverview;
  private spoken: string | null = null;
  private selfTalk: SelfTalkResult | null = null;
  private sayIt: SayItPrompt[] = [];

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

  askingToSayIt(prompts: SayItPrompt[]): this {
    this.sayIt = prompts;
    return this;
  }

  async install(): Promise<void> {
    const seed: CheckInSeed = {
      overview: this.overview,
      spoken: this.spoken,
      selfTalk: this.selfTalk,
      sayIt: this.sayIt,
    };
    await this.page.addInitScript((state: CheckInSeed) => {
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      let overview = state.overview;
      const waiting = [...state.sayIt];
      const served = new Map<number, SayItPrompt>();
      const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
        get_check_in_overview: () => overview,
        save_check_in_settings: (args) => {
          const settings = args.settings as CheckInOverview['settings'];
          overview = { ...overview, settings };
          return settings;
        },
        snooze_check_ins: () => {
          const until = Date.now() + 60 * 60 * 1000;
          overview = {
            ...overview,
            snoozed_until_ms: until,
            prompt_status: { kind: 'busy', until_ms: until },
          };
          return null;
        },
        resume_check_ins: () => {
          overview = { ...overview, snoozed_until_ms: null, prompt_status: { kind: 'on' } };
          return null;
        },
        fit_check_in_panel: () => null,
        finish_check_in: () => null,
        hide_check_in_panel: () => null,
        open_in_main_window: () => null,
        next_say_it_prompt: () => {
          const next = waiting.shift() ?? null;
          if (next !== null) served.set(next.id, next);
          return next;
        },
        answer_say_it_prompt: (args) => {
          const prompt = served.get(Number(args.prompt_id));
          const answer = String(args.answer);
          const passed = prompt !== undefined && answer.toLowerCase().includes(prompt.target);
          return {
            passed,
            answer,
            natural: 'I am tired today; however, I keep working.',
            why: passed ? null : `Use "${prompt?.target}" in your sentence.`,
            counted: passed && args.input === 'spoken',
          };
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
