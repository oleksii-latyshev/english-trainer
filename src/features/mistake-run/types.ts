import type { Effect } from 'effect';
import type { CaptureView } from '@/core/answer-capture';
import type { MistakesService } from '@/core/mistakes';

export type ExercisePhase = 'open' | 'passed' | 'missed' | 'checking' | 'check-failed';

export type SpokenTarget = {
  readonly key: string;
  readonly onTranscript: (transcript: string) => Effect.Effect<void, unknown, MistakesService>;
};

export type SpokenView = CaptureView | { readonly tag: 'busy' };
