import type { Effect } from 'effect';
import type { Reactivity } from 'effect/reactivity';
import type { CaptureView } from '@/core/answer-capture';
import type { DailyPhrasesService, PhraseDrillService } from '@/core/phrase-drill';

export type SpokenTarget = {
  readonly key: string;
  readonly onTranscript: (
    transcript: string,
  ) => Effect.Effect<
    void,
    unknown,
    PhraseDrillService | DailyPhrasesService | Reactivity.Reactivity
  >;
};

export type SpokenView = CaptureView | { readonly tag: 'busy' };
