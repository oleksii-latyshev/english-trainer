import { Effect, Stream } from 'effect';
import { Atom } from 'effect/reactivity';
import { CheckInService } from '../services/check-in-service';
import type { CheckInSettings, OpenRequest } from '../types';
import { runtime } from './runtime';

export const CHECK_IN = ['check-in'];

export const checkInOverviewAtom = runtime
  .atom(Effect.flatMap(CheckInService, (service) => service.overview))
  .pipe(Atom.runtime.withReactivity(CHECK_IN));

export const saveCheckInSettingsAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('saveCheckInSettings')(function* (settings: CheckInSettings) {
      const service = yield* CheckInService;
      return yield* service.saveSettings(settings);
    }),
    { reactivityKeys: CHECK_IN },
  ),
);

export const finishCheckInAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('finishCheckIn')(function* () {
      const service = yield* CheckInService;
      yield* service.finish;
    }),
    { reactivityKeys: CHECK_IN },
  ),
);

export const openRequestAtom = Atom.keepAlive(Atom.make<OpenRequest | null>(null));

export const openRequestsListenerAtom = runtime.atom((get) =>
  Effect.flatMap(CheckInService, (service) =>
    Stream.runForEach(service.openRequests, (path) =>
      Effect.sync(() =>
        get.registry.update(openRequestAtom, (previous) => ({
          path,
          id: (previous?.id ?? 0) + 1,
        })),
      ),
    ),
  ),
);
