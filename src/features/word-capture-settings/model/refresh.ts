import { Effect, Stream } from 'effect';
import { wordCaptureOverviewAtom, wordCaptureRuntime } from '@/core/word-capture';

export const refreshOnFocusAtom = wordCaptureRuntime.atom((get) =>
  Stream.fromEventListener(window, 'focus').pipe(
    Stream.runForEach(() => Effect.sync(() => get.refresh(wordCaptureOverviewAtom))),
  ),
);
