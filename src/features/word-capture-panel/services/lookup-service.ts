import { Context, Effect, Layer } from 'effect';
import {
  Ipc,
  invokeCommand,
  type TextExplanation,
  TextExplanationSchema,
  type TextTranslation,
  TextTranslationSchema,
  type TranslationRequest,
} from '@/core/ipc';
import type { WordCaptureFailure } from '@/core/word-capture';

type LookupServiceShape = {
  readonly translate: (
    request: TranslationRequest,
  ) => Effect.Effect<TextTranslation, WordCaptureFailure>;
  readonly explain: (
    request: TranslationRequest,
  ) => Effect.Effect<TextExplanation, WordCaptureFailure>;
};

export class LookupService extends Context.Service<LookupService, LookupServiceShape>()(
  'features/word-capture-panel/LookupService',
) {
  static readonly layer = Layer.effect(
    LookupService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return {
        translate: (request) =>
          invokeCommand(ipc, 'translate_text', TextTranslationSchema, { request }),
        explain: (request) =>
          invokeCommand(ipc, 'explain_text', TextExplanationSchema, { request }),
      };
    }),
  );
}
