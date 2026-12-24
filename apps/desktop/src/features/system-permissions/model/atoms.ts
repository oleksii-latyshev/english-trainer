import { Effect, Stream } from 'effect';
import { SystemPermissionsService } from '../services/system-permissions-service';
import { runtime } from './runtime';

export const systemPermissionsAtom = runtime.atom(
  Effect.gen(function* () {
    const service = yield* SystemPermissionsService;
    return yield* service.read;
  }),
);

export const refreshOnFocusAtom = runtime.atom((get) =>
  Stream.fromEventListener(window, 'focus').pipe(
    Stream.runForEach(() => Effect.sync(() => get.refresh(systemPermissionsAtom))),
  ),
);
