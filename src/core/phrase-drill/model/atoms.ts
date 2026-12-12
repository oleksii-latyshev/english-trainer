import { Effect, Option, Stream } from 'effect';
import { AsyncResult, Atom, Reactivity } from 'effect/reactivity';
import { DailyPhrasesService } from '../services/daily-phrases-service';
import { PhraseDrillService } from '../services/phrase-drill-service';
import { runtime } from './runtime';

export const PHRASE_DRILLS = ['phrase-drills'];

const phraseDrillOfferAtom = runtime
  .atom(Effect.flatMap(PhraseDrillService, (service) => service.start(null)))
  .pipe(Atom.runtime.withReactivity(PHRASE_DRILLS));

export const hasPhraseDrillAtom = Atom.make((get): boolean =>
  Option.match(AsyncResult.value(get(phraseDrillOfferAtom)), {
    onNone: () => false,
    onSome: (view) => view.state !== 'empty',
  }),
);

export const phraseDrillUpdatesAtom = runtime.atom(
  Effect.flatMap(PhraseDrillService, (service) =>
    Stream.runForEach(service.updates, () => Reactivity.invalidate(PHRASE_DRILLS)),
  ),
);

export const todayPhrasesAtom = runtime.atom(
  Effect.flatMap(DailyPhrasesService, (service) => service.today()),
);
