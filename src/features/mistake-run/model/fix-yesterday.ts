import { Effect } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import { ipcFailureMessage } from '@/core/ipc';
import {
  type FixYesterdayView,
  type InputKind,
  MISTAKES,
  type MistakesFailure,
  MistakesService,
  mistakesRuntime,
} from '@/core/mistakes';
import { toast } from '@/shared/ui/toast';

const ANSWER_FAILED = 'Could not save your answer. Please try again.';

export const fixYesterdayViewAtom = Atom.make<FixYesterdayView | null>(null);

export const fixYesterdayPinAtom = Atom.make<number | null>(null);

export const fixYesterdayLoadAtom = mistakesRuntime.atom((get) =>
  Effect.gen(function* () {
    const service = yield* MistakesService;
    const view = yield* service.startFixYesterday();
    get.registry.set(fixYesterdayViewAtom, view);
    get.registry.set(fixYesterdayPinAtom, null);
    return view;
  }),
);

function withSettledResults(shown: FixYesterdayView, latest: FixYesterdayView): FixYesterdayView {
  return {
    cards: shown.cards.map((card) => {
      const settled = latest.cards.find((other) => other.position === card.position)?.result;
      return card.result && settled ? { ...card, result: settled } : card;
    }),
  };
}

export const fixYesterdaySettledAtom = mistakesRuntime
  .atom((get) =>
    Effect.gen(function* () {
      if (get.registry.get(fixYesterdayViewAtom) === null) return;
      const service = yield* MistakesService;
      const latest = yield* service.startFixYesterday();
      const shown = get.registry.get(fixYesterdayViewAtom);
      if (shown) get.registry.set(fixYesterdayViewAtom, withSettledResults(shown, latest));
    }),
  )
  .pipe(Atom.runtime.withReactivity(MISTAKES));

function reportFailure<A>(effect: Effect.Effect<A, MistakesFailure>) {
  return effect.pipe(
    Effect.tapError((failure) =>
      Effect.sync(() => toast.danger(ipcFailureMessage(failure, ANSWER_FAILED))),
    ),
  );
}

export type FixYesterdayAnswer = {
  readonly position: number;
  readonly answer: string | null;
  readonly input: InputKind;
};

const saveFixYesterdayAnswer = Effect.fn('saveFixYesterdayAnswer')(function* (
  registry: AtomRegistry.AtomRegistry,
  request: FixYesterdayAnswer,
) {
  const service = yield* MistakesService;
  const view = yield* reportFailure(
    service.answerFixYesterday(request.position, request.answer, request.input),
  );
  registry.set(fixYesterdayViewAtom, view);
});

export const answerFixYesterdayAtom = Atom.keepAlive(
  mistakesRuntime.fn(
    Effect.fn('answerFixYesterday')(function* (request: FixYesterdayAnswer, get: Atom.FnContext) {
      yield* saveFixYesterdayAnswer(get.registry, request);
    }),
    { reactivityKeys: MISTAKES },
  ),
);

export const saveFixYesterdaySaid = Effect.fn('saveFixYesterdaySaid')(function* (
  registry: AtomRegistry.AtomRegistry,
  position: number,
  transcript: string,
) {
  const service = yield* MistakesService;
  const view = yield* reportFailure(service.sayFixYesterday(position, transcript));
  registry.set(fixYesterdayViewAtom, view);
  registry.set(fixYesterdayPinAtom, position);
});

export type FixYesterdayNext = { readonly position: number; readonly isSaid: boolean };

export const nextFixYesterdayAtom = Atom.keepAlive(
  mistakesRuntime.fn(
    Effect.fn('nextFixYesterday')(function* (request: FixYesterdayNext, get: Atom.FnContext) {
      if (!request.isSaid) {
        const service = yield* MistakesService;
        const view = yield* reportFailure(service.sayFixYesterday(request.position, null));
        get.registry.set(fixYesterdayViewAtom, view);
      }
      get.registry.set(fixYesterdayPinAtom, null);
    }),
  ),
);
