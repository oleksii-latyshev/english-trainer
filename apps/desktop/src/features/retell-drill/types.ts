import type { IpcDecodeError, IpcError, RetellOutcomeSchema } from '@/core/ipc';
import type { RoundNumber, RoundPlan } from './helpers/round-plan';

export type RetellOutcomeView = typeof RetellOutcomeSchema.Type;

export type RetellFailure = IpcError | IpcDecodeError;

export type RetellLesson = {
  readonly prompt: string;
  readonly sourceLine: string;
  readonly goalLine: string;
  readonly roundSeconds: readonly number[];
  readonly paceLine: string;
};

export type RetellFinished = {
  readonly sessionId: number;
  readonly wordsPerMinute: number;
};

export type DrillRun = { readonly prompt: string; readonly plan: RoundPlan };

export type DrillPhase =
  | { readonly tag: 'idle' }
  | { readonly tag: 'announcing'; readonly round: RoundNumber; readonly plan: RoundPlan }
  | {
      readonly tag: 'recording';
      readonly round: RoundNumber;
      readonly plan: RoundPlan;
      readonly elapsedMs: number;
      readonly limitMs: number;
    }
  | { readonly tag: 'transcribing'; readonly round: RoundNumber; readonly plan: RoundPlan }
  | { readonly tag: 'saving' }
  | { readonly tag: 'done'; readonly outcome: RetellOutcomeView; readonly prompt: string }
  | { readonly tag: 'failed'; readonly message: string };
