import type { IpcDecodeError, IpcError, RetellOutcomeSchema } from '@/core/ipc';
import type { RoundNumber } from './helpers/round-plan';

export type RetellOutcomeView = typeof RetellOutcomeSchema.Type;

export type RetellFailure = IpcError | IpcDecodeError;

export type DrillPhase =
  | { readonly tag: 'idle' }
  | { readonly tag: 'announcing'; readonly round: RoundNumber }
  | {
      readonly tag: 'recording';
      readonly round: RoundNumber;
      readonly elapsedMs: number;
      readonly limitMs: number;
    }
  | { readonly tag: 'transcribing'; readonly round: RoundNumber }
  | { readonly tag: 'saving' }
  | { readonly tag: 'done'; readonly outcome: RetellOutcomeView; readonly prompt: string }
  | { readonly tag: 'failed'; readonly message: string };
