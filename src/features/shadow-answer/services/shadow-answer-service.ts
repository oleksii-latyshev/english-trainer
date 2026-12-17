import { Context, Effect, Layer } from 'effect';
import { Ipc, invokeCommand, ShadowTakeSchema } from '@/core/ipc';
import type { ShadowFailure, ShadowTake } from '../types';

type ShadowAnswerServiceShape = {
  readonly checkChunk: (
    chunk: string,
    transcript: string,
  ) => Effect.Effect<ShadowTake, ShadowFailure>;
};

export class ShadowAnswerService extends Context.Service<
  ShadowAnswerService,
  ShadowAnswerServiceShape
>()('features/shadow-answer/ShadowAnswerService') {
  static readonly layer = Layer.effect(
    ShadowAnswerService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return {
        checkChunk: (chunk, transcript) =>
          invokeCommand(ipc, 'check_shadow_chunk', ShadowTakeSchema, { chunk, transcript }),
      };
    }),
  );
}
