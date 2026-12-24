import { Data } from 'effect';
import type { IpcDecodeError, IpcError } from '@/core/ipc';

export class WordNotFound extends Data.TaggedError('WordNotFound') {}

export type WordHelpFailure = IpcError | IpcDecodeError | WordNotFound;

export type WordTarget = {
  readonly sessionId: number;
  readonly sequence: number;
  readonly question: string;
};

export type WordHelpState =
  | { readonly tag: 'closed' }
  | { readonly tag: 'open'; readonly target: WordTarget }
  | {
      readonly tag: 'loading';
      readonly target: WordTarget;
      readonly word: string;
      readonly request: number;
    }
  | { readonly tag: 'failed'; readonly target: WordTarget; readonly message: string };

export type WordAnswer = {
  readonly target: WordTarget;
  readonly word: string;
  readonly english: string;
};
