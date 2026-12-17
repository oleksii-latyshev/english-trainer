import { Context, Effect, Layer, Schema } from 'effect';
import { DailyPhrasesViewSchema, Ipc, invokeCommand, TodayPhraseSchema } from '@/core/ipc';
import type {
  DailyPhrasesView,
  EarlierAnswer,
  PhraseAnswer,
  PhraseDrillFailure,
  TodayPhrase,
} from '../types';

type DailyPhrasesServiceShape = {
  readonly start: () => Effect.Effect<DailyPhrasesView, PhraseDrillFailure>;
  readonly answer: (answer: PhraseAnswer) => Effect.Effect<DailyPhrasesView, PhraseDrillFailure>;
  readonly answerEarlier: (
    answer: EarlierAnswer,
  ) => Effect.Effect<DailyPhrasesView, PhraseDrillFailure>;
  readonly today: () => Effect.Effect<readonly TodayPhrase[], PhraseDrillFailure>;
};

export class DailyPhrasesService extends Context.Service<
  DailyPhrasesService,
  DailyPhrasesServiceShape
>()('core/phrase-drill/DailyPhrasesService') {
  static readonly layer = Layer.effect(
    DailyPhrasesService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return {
        start: () => invokeCommand(ipc, 'start_daily_phrases', DailyPhrasesViewSchema),
        answer: (answer) =>
          invokeCommand(ipc, 'answer_daily_phrase', DailyPhrasesViewSchema, { ...answer }),
        answerEarlier: (answer) =>
          invokeCommand(ipc, 'answer_earlier_phrase', DailyPhrasesViewSchema, { ...answer }),
        today: () => invokeCommand(ipc, 'get_today_phrases', Schema.Array(TodayPhraseSchema)),
      };
    }),
  );
}
