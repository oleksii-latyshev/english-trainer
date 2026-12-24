import { Context, Effect, Layer } from 'effect';
import { Ipc, invokeCommand, invokeUnitCommand, ProgressSchema } from '@/core/ipc';
import type { ProgressFailure, ProgressSnapshot } from '../types';

type ProgressServiceShape = {
  readonly progress: Effect.Effect<ProgressSnapshot, ProgressFailure>;
  readonly setPaceTarget: (wordsPerMinute: number) => Effect.Effect<void, ProgressFailure>;
};

export class ProgressService extends Context.Service<ProgressService, ProgressServiceShape>()(
  'features/progress/ProgressService',
) {
  static readonly layer = Layer.effect(
    ProgressService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return {
        progress: invokeCommand(ipc, 'get_progress', ProgressSchema),
        setPaceTarget: (wordsPerMinute) =>
          invokeUnitCommand(ipc, 'set_pace_target', { wordsPerMinute }),
      };
    }),
  );
}
