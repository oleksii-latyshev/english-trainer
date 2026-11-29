import type { Page } from '@playwright/test';
import { interviewClosingLine, interviewQuestions } from '../../data/interview';

type InterviewSeed = {
  questions: readonly string[];
  closingLine: string;
};

export class InterviewBackend {
  private enabled = false;

  constructor(private readonly page: Page) {}

  available(): this {
    this.enabled = true;
    return this;
  }

  async install(): Promise<void> {
    if (!this.enabled) return;
    const seed: InterviewSeed = {
      questions: interviewQuestions,
      closingLine: interviewClosingLine,
    };
    await this.page.addInitScript((state: InterviewSeed) => {
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      const total = state.questions.length;
      internals.invoke = async (command, args = {}) => {
        const result = await originalInvoke(command, args);
        const options: unknown = args.options;
        const isInterviewStart =
          command === 'start_practice_session' &&
          typeof options === 'object' &&
          options !== null &&
          Reflect.get(options, 'mock_interview') === true;
        if (isInterviewStart && harness.activeSession) {
          const session = {
            ...harness.activeSession,
            opening_question: state.questions[0],
            target_turns: total,
            topic_label: 'Job interview (Behavioural)',
            interview: { question_number: 1, question_total: total, is_finished: false },
          };
          harness.activeSession = session;
          return session;
        }
        if (command !== 'send_practice_turn' || !harness.activeSession?.interview) return result;
        const answered = harness.activeSession.turn_count;
        const isFinished = answered >= total;
        const interview = {
          question_number: Math.min(answered + 1, total),
          question_total: total,
          is_finished: isFinished,
        };
        harness.activeSession = { ...harness.activeSession, interview };
        return {
          ...Object(result),
          spoken_reply: isFinished ? state.closingLine : 'Thank you.',
          question: isFinished ? null : state.questions[answered],
          is_complete: isFinished,
          interview,
        };
      };
    }, seed);
  }
}
