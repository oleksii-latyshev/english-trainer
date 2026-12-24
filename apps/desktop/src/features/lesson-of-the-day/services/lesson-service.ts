import { Context, Effect, Layer, Schema } from 'effect';
import { DailyLessonViewSchema, Ipc, invokeCommand, type LessonLength } from '@/core/ipc';
import type { LessonFailure, LessonStepId, LessonView, StepEvidence } from '../types';

type LessonServiceShape = {
  readonly today: Effect.Effect<LessonView | null, LessonFailure>;
  readonly start: (length: LessonLength) => Effect.Effect<LessonView, LessonFailure>;
  readonly complete: (evidence: StepEvidence) => Effect.Effect<LessonView, LessonFailure>;
  readonly skip: (step: LessonStepId) => Effect.Effect<LessonView, LessonFailure>;
};

export class LessonService extends Context.Service<LessonService, LessonServiceShape>()(
  'features/lesson-of-the-day/LessonService',
) {
  static readonly layer = Layer.effect(
    LessonService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return {
        today: invokeCommand(ipc, 'get_lesson', Schema.NullOr(DailyLessonViewSchema)),
        start: (length) => invokeCommand(ipc, 'start_lesson', DailyLessonViewSchema, { length }),
        complete: (evidence) =>
          invokeCommand(ipc, 'complete_lesson_step', DailyLessonViewSchema, {
            step: evidence.step,
            sessionId: evidence.sessionId ?? null,
            wordsPerMinute: evidence.wordsPerMinute ?? null,
          }),
        skip: (step) => invokeCommand(ipc, 'skip_lesson_step', DailyLessonViewSchema, { step }),
      };
    }),
  );
}
