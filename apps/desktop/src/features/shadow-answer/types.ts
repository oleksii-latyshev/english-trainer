import type { CaptureView } from '@/core/answer-capture';
import type { IpcDecodeError, IpcError, ShadowTakeSchema } from '@/core/ipc';

export type ShadowTake = typeof ShadowTakeSchema.Type;

export type ShadowFailure = IpcError | IpcDecodeError;

export type ChunkTake = {
  readonly heard: string;
  readonly take: ShadowTake;
};

export type ShadowRun = {
  readonly text: string;
  readonly chunks: readonly string[];
  readonly index: number;
  readonly takes: readonly (ChunkTake | null)[];
  readonly checkFailed: boolean;
};

export type ChunkCaptureView = CaptureView | { readonly tag: 'busy' };
