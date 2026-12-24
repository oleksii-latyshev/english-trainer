import { Context, Effect, Layer } from 'effect';
import {
  GapCheckSchema,
  Ipc,
  invokeCommand,
  ModelAnswerViewSchema,
  ShadowTakeSchema,
} from '@/core/ipc';
import type {
  AnswerTopic,
  GapResult,
  ModelAnswer,
  ModelAnswerFailure,
  ShadowResult,
} from '../types';

type ModelAnswerServiceShape = {
  readonly today: Effect.Effect<ModelAnswer, ModelAnswerFailure>;
  readonly prepare: (topic: AnswerTopic) => Effect.Effect<ModelAnswer, ModelAnswerFailure>;
  readonly checkTake: (
    index: number,
    transcript: string,
  ) => Effect.Effect<ShadowResult, ModelAnswerFailure>;
  readonly checkGap: (index: number, typed: string) => Effect.Effect<GapResult, ModelAnswerFailure>;
};

export class ModelAnswerService extends Context.Service<
  ModelAnswerService,
  ModelAnswerServiceShape
>()('features/model-answer/ModelAnswerService') {
  static readonly layer = Layer.effect(
    ModelAnswerService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return {
        today: invokeCommand(ipc, 'get_model_answer', ModelAnswerViewSchema),
        prepare: (topic) =>
          invokeCommand(ipc, 'prepare_model_answer', ModelAnswerViewSchema, {
            topicId: topic.topicId,
            topicCustom: topic.topicCustom,
          }),
        checkTake: (index, transcript) =>
          invokeCommand(ipc, 'check_shadow_take', ShadowTakeSchema, { index, transcript }),
        checkGap: (index, typed) =>
          invokeCommand(ipc, 'check_phrase_gap', GapCheckSchema, { index, typed }),
      };
    }),
  );
}
