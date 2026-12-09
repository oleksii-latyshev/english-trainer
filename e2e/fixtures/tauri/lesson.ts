import type { Page } from '@playwright/test';
import { lessonPrompt } from '../../data/lesson';

type Pace = { recent: number; target: number };

type LessonSeed = { hasDueReview: boolean; pace: Pace | null; prompt: string };

export class LessonBackend {
  private seed: LessonSeed = { hasDueReview: false, pace: null, prompt: lessonPrompt };

  withDueReview(): this {
    this.seed = { ...this.seed, hasDueReview: true };
    return this;
  }

  pacing(pace: Pace): this {
    this.seed = { ...this.seed, pace };
    return this;
  }

  async install(): Promise<void> {
    await this.page.addInitScript((seed: LessonSeed) => {
      type Step = 'warmup' | 'talk' | 'debrief' | 'lock_in' | 'retell';
      type Status = 'pending' | 'done' | 'skipped' | 'not_needed';
      type Lesson = {
        statuses: Record<Step, Status>;
        sessionId: number | null;
        retellWordsPerMinute: number | null;
      };
      const ORDER: Step[] = ['warmup', 'talk', 'debrief', 'lock_in', 'retell'];
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      let lesson: Lesson | null = null;

      function refuse(message: string): never {
        throw { code: 'invalid_request', message };
      }
      function today(): Lesson {
        if (!lesson) throw { code: 'invalid_session', message: 'No lesson today.' };
        return lesson;
      }
      function current(of: Lesson): Step | 'result' {
        return ORDER.find((step) => of.statuses[step] === 'pending') ?? 'result';
      }
      function isBelowTarget(): boolean {
        return seed.pace !== null && seed.pace.recent < seed.pace.target;
      }
      function view(of: Lesson) {
        return {
          day: '2026-12-09',
          current: current(of),
          steps: ORDER.map((step) => ({ step, status: of.statuses[step] })),
          session_id: of.sessionId,
          retell: {
            prompt: seed.prompt,
            from_conversation: of.sessionId !== null,
            round_seconds: isBelowTarget() ? [120, 90, 60] : [120],
            pace: seed.pace,
            is_below_target: isBelowTarget(),
          },
          retell_words_per_minute: of.retellWordsPerMinute,
        };
      }
      function step(args: Record<string, unknown>): Step {
        const named = args.step;
        const found = ORDER.find((item) => item === named);
        if (!found) refuse('That step is not up next in today’s lesson.');
        return found;
      }
      function requireCurrent(of: Lesson, named: Step): void {
        if (current(of) !== named) refuse('That step is not up next in today’s lesson.');
      }
      function start() {
        if (!lesson) {
          lesson = {
            statuses: {
              warmup: seed.hasDueReview ? 'pending' : 'not_needed',
              talk: 'pending',
              debrief: 'pending',
              lock_in: 'pending',
              retell: 'pending',
            },
            sessionId: null,
            retellWordsPerMinute: null,
          };
        }
        return view(lesson);
      }
      function complete(args: Record<string, unknown>) {
        const of = today();
        const named = step(args);
        if (of.statuses[named] === 'done') return view(of);
        requireCurrent(of, named);
        if (named === 'talk') {
          if (typeof args.sessionId !== 'number') refuse('Finish the conversation first.');
          of.sessionId = args.sessionId;
        }
        if (named === 'retell') {
          if (typeof args.wordsPerMinute !== 'number') refuse('Finish the retelling first.');
          of.retellWordsPerMinute = args.wordsPerMinute;
        }
        of.statuses[named] = 'done';
        return view(of);
      }
      function skip(args: Record<string, unknown>) {
        const of = today();
        const named = step(args);
        if (of.statuses[named] === 'skipped') return view(of);
        requireCurrent(of, named);
        of.statuses[named] = 'skipped';
        if (named === 'talk') {
          of.statuses.debrief = 'not_needed';
          of.statuses.lock_in = 'not_needed';
        }
        return view(of);
      }
      const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
        get_lesson: () => (lesson ? view(lesson) : null),
        start_lesson: start,
        complete_lesson_step: complete,
        skip_lesson_step: skip,
      };
      internals.invoke = async (command, args = {}) => {
        const handler = handlers[command];
        if (!handler) return originalInvoke(command, args);
        harness.calls.push({ command, args });
        return handler(args);
      };
    }, this.seed);
  }

  constructor(private readonly page: Page) {}
}
