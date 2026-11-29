import { Effect, Option } from 'effect';
import { AsyncResult, Atom } from 'effect/reactivity';
import { offersAppleOnDevice, platformWording } from '../helpers/platform-wording';
import { PlatformService } from '../services/platform-service';
import { runtime } from './runtime';

const platformResultAtom = runtime.atom(
  Effect.gen(function* () {
    const service = yield* PlatformService;
    return yield* service.get;
  }),
);

const platformAtom = Atom.make((get) =>
  Option.getOrNull(AsyncResult.value(get(platformResultAtom))),
);

export const platformWordingAtom = Atom.make((get) => platformWording(get(platformAtom)));

export const offersAppleOnDeviceAtom = Atom.make((get) => offersAppleOnDevice(get(platformAtom)));
