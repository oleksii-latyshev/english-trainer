import { Effect, Option } from 'effect';
import { AsyncResult, Atom } from 'effect/reactivity';
import { SayBetterService } from '../services/say-better-service';
import { runtime } from './runtime';

export const SAY_BETTER = ['say-better'];

const sayBetterOverviewAtom = runtime
  .atom(Effect.flatMap(SayBetterService, (service) => service.overview))
  .pipe(Atom.runtime.withReactivity(SAY_BETTER));

export const dueSayBetterCountAtom = Atom.make((get): number =>
  Option.match(AsyncResult.value(get(sayBetterOverviewAtom)), {
    onNone: () => 0,
    onSome: (overview) => overview.due_count,
  }),
);
