import { Context, Effect, Layer, Schema } from 'effect';
import {
  Ipc,
  invokeCommand,
  invokeUnitCommand,
  RetellOutcomeSchema,
  type RetellRoundInput,
} from '@/core/ipc';
import type { RetellFailure, RetellOutcomeView } from '../types';

type RetellServiceShape = {
  readonly prompt: (offset: number) => Effect.Effect<string, RetellFailure>;
  readonly finish: (
    prompt: string,
    rounds: readonly RetellRoundInput[],
  ) => Effect.Effect<RetellOutcomeView, RetellFailure>;
  readonly reviewLastRound: (sessionId: number) => Effect.Effect<void, RetellFailure>;
};

export class RetellService extends Context.Service<RetellService, RetellServiceShape>()(
  'features/retell-drill/RetellService',
) {
  static readonly layer = Layer.effect(
    RetellService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return {
        prompt: (offset) => invokeCommand(ipc, 'get_retell_prompt', Schema.String, { offset }),
        finish: (prompt, rounds) =>
          invokeCommand(ipc, 'finish_retelling', RetellOutcomeSchema, { prompt, rounds }),
        reviewLastRound: (sessionId) =>
          invokeUnitCommand(ipc, 'review_retell_round', { sessionId }),
      };
    }),
  );
}
