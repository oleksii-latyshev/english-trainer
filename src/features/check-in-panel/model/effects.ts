import { Effect, Stream } from 'effect';
import { CheckInService, checkInOverviewAtom, checkInRuntime } from '@/core/check-in';
import { learningMemoryAtom } from '@/core/learning-memory';
import { openSayIt } from './commands';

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

export const sayItRequestsAtom = checkInRuntime.atom((get) =>
  Effect.flatMap(CheckInService, (service) =>
    Stream.runForEach(service.sayItRequests, () =>
      service.overview.pipe(
        Effect.map((overview) => overview.phrase_of_hour.phrase),
        Effect.catch(() => Effect.succeed(undefined)),
        Effect.flatMap((phrase) =>
          Effect.sync(() => {
            get.refresh(checkInOverviewAtom);
            openSayIt(get.registry, phrase);
          }),
        ),
      ),
    ),
  ),
);
