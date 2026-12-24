import type { Page } from '@playwright/test';
import type { PracticeDialogue } from '@/core/ipc/bindings/PracticeDialogue';
import type { PracticeSession } from '@/core/ipc/bindings/PracticeSession';
import {
  estimateBrief,
  estimateClosingLine,
  estimateDebrief,
  estimateLines,
} from '../../data/role-play';

type RolePlaySeed = {
  lines: readonly string[];
  closingLine: string;
  brief: NonNullable<PracticeSession['role_play']>;
  debrief: NonNullable<PracticeDialogue['role_play']>;
};

export class RolePlayBackend {
  private enabled = false;

  constructor(private readonly page: Page) {}

  available(): this {
    this.enabled = true;
    return this;
  }

  async install(): Promise<void> {
    if (!this.enabled) return;
    const seed: RolePlaySeed = {
      lines: estimateLines,
      closingLine: estimateClosingLine,
      brief: estimateBrief,
      debrief: estimateDebrief,
    };
    await this.page.addInitScript((state: RolePlaySeed) => {
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      const total = state.lines.length;
      function isRolePlayStart(command: string, args: Record<string, unknown>): boolean {
        const options = args.options;
        if (command !== 'start_practice_session' || typeof options !== 'object' || !options) {
          return false;
        }
        const topic = Reflect.get(options, 'topic_id');
        return typeof topic === 'string' && topic.startsWith('role_play_');
      }
      function started(current: PracticeSession) {
        const session = {
          ...current,
          opening_question: state.lines[0],
          target_turns: total,
          topic_label: 'Role-play: Push back on an estimate',
          interview: { question_number: 1, question_total: total, is_finished: false },
          role_play: state.brief,
        };
        harness.activeSession = session;
        return session;
      }
      function answered(current: PracticeSession, result: unknown) {
        const count = current.turn_count;
        const isFinished = count >= total;
        const interview = {
          question_number: Math.min(count + 1, total),
          question_total: total,
          is_finished: isFinished,
        };
        harness.activeSession = { ...current, interview };
        return {
          ...Object(result),
          spoken_reply: isFinished ? state.closingLine : 'Okay.',
          question: isFinished ? null : state.lines[count],
          is_complete: isFinished,
          interview,
        };
      }
      internals.invoke = async (command, args = {}) => {
        const result = await originalInvoke(command, args);
        if (isRolePlayStart(command, args) && harness.activeSession)
          return started(harness.activeSession);
        if (command === 'get_practice_dialogue') {
          return { ...Object(result), role_play: state.debrief };
        }
        if (command === 'send_practice_turn' && harness.activeSession?.interview) {
          return answered(harness.activeSession, result);
        }
        return result;
      };
    }, seed);
  }
}
