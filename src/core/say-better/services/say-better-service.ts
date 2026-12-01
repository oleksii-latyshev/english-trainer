import { Context, Effect, Layer } from 'effect';
import {
  Ipc,
  invokeCommand,
  RehearsalResultSchema,
  RehearsalRunSchema,
  SayBetterOverviewSchema,
  SayBetterResultSchema,
  SayBetterRunSchema,
} from '@/core/ipc';
import type {
  AnswerTarget,
  RehearsalAnswer,
  RehearsalResult,
  RehearsalRun,
  SayBetterFailure,
  SayBetterOverview,
  SayBetterResult,
  SayBetterRun,
} from '../types';

type SayBetterServiceShape = {
  readonly overview: Effect.Effect<SayBetterOverview, SayBetterFailure>;
  readonly start: Effect.Effect<SayBetterRun, SayBetterFailure>;
  readonly answer: (
    target: AnswerTarget,
    transcript: string,
  ) => Effect.Effect<SayBetterResult, SayBetterFailure>;
  readonly startRehearsal: (
    sessionId: number | null,
  ) => Effect.Effect<RehearsalRun, SayBetterFailure>;
  readonly answerRehearsal: (
    answer: RehearsalAnswer,
  ) => Effect.Effect<RehearsalResult, SayBetterFailure>;
};

export class SayBetterService extends Context.Service<SayBetterService, SayBetterServiceShape>()(
  'core/say-better/SayBetterService',
) {
  static readonly layer = Layer.effect(
    SayBetterService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return {
        overview: invokeCommand(ipc, 'get_say_better_overview', SayBetterOverviewSchema),
        start: invokeCommand(ipc, 'start_say_better_run', SayBetterRunSchema),
        answer: (target, transcript) =>
          invokeCommand(ipc, 'answer_say_better_card', SayBetterResultSchema, {
            sessionId: target.sessionId,
            sequence: target.sequence,
            transcript,
          }),
        startRehearsal: (sessionId) =>
          invokeCommand(ipc, 'start_rehearsal', RehearsalRunSchema, { sessionId }),
        answerRehearsal: (answer) =>
          invokeCommand(ipc, 'answer_rehearsal', RehearsalResultSchema, { ...answer }),
      };
    }),
  );
}
