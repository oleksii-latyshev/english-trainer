import { Effect, Stream } from 'effect';
import { checkInOverviewAtom, checkInRuntime } from '@/core/check-in';
import { learningMemoryAtom } from '@/core/learning-memory';

export const panelShownAtom = checkInRuntime.atom((get) =>
  Stream.merge(
    Stream.fromEventListener(window, 'focus'),
    Stream.fromEventListener(document, 'visibilitychange'),
  ).pipe(
    Stream.runForEach(() =>
      Effect.sync(() => {
        get.refresh(checkInOverviewAtom);
        get.refresh(learningMemoryAtom);
      }),
    ),
  ),
);
