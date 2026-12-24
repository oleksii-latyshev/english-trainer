import { Context, Effect, Layer } from 'effect';
import { Ipc, invokeCommand, RescueResponseSchema } from '@/core/ipc';
import { type WordHelpFailure, WordNotFound, type WordTarget } from '../types';

type WordHelpServiceShape = {
  readonly english: (target: WordTarget, word: string) => Effect.Effect<string, WordHelpFailure>;
};

export class WordHelpService extends Context.Service<WordHelpService, WordHelpServiceShape>()(
  'features/word-help/WordHelpService',
) {
  static readonly layer = Layer.effect(
    WordHelpService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return {
        english: (target, word) =>
          invokeCommand(ipc, 'rescue_answer', RescueResponseSchema, {
            session_id: target.sessionId,
            sequence: target.sequence,
            request: {
              kind: 'missing_word',
              question: target.question,
              partial_transcript: '',
              description: word,
            },
          }).pipe(
            Effect.flatMap((response) => {
              const english = response.kind === 'missing_word' ? response.candidates[0] : undefined;
              return english === undefined
                ? Effect.fail(new WordNotFound())
                : Effect.succeed(english);
            }),
          ),
      };
    }),
  );
}
