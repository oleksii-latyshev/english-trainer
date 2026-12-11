import { Effect } from 'effect';
import { Atom, type AtomRegistry, Reactivity } from 'effect/reactivity';
import { ipcFailureMessage } from '@/core/ipc';
import {
  type DrillNext,
  PHRASE_DRILLS,
  type PhraseDrillAnswered,
  PhraseDrillService,
  type PhraseDrillView,
  phraseDrillRuntime,
} from '@/core/phrase-drill';
import { toast } from '@/shared/ui/toast';

const ANSWER_FAILED = 'Could not check your answer. Please try again.';
const RETRY_FAILED = 'Could not prepare the phrases. Please try again.';

export type DrillShown = { readonly step: DrillNext; readonly answered: PhraseDrillAnswered };

export type DrillRun = { readonly view: PhraseDrillView; readonly shown: DrillShown | null };

export type DrillKey = number | null;

export const drillRunAtom = Atom.family((_key: DrillKey) => Atom.make<DrillRun | null>(null));

export const fillDraftAtom = Atom.family((_key: string) => Atom.make(''));

export const drillLoadAtom = Atom.family((key: DrillKey) =>
  phraseDrillRuntime
    .atom((get) =>
      Effect.gen(function* () {
        const service = yield* PhraseDrillService;
        const current = get.registry.get(drillRunAtom(key));
        if (current !== null && current.view.state === 'ready') return current.view;
        const view = yield* service.start(current?.view.session_id ?? key);
        get.registry.set(drillRunAtom(key), { view, shown: current?.shown ?? null });
        return view;
      }),
    )
    .pipe(Atom.runtime.withReactivity(PHRASE_DRILLS)),
);

export type DrillAnswerInput = {
  readonly key: DrillKey;
  readonly view: PhraseDrillView;
  readonly step: DrillNext;
  readonly answer: string;
};

export const saveDrillAnswer = Effect.fn('saveDrillAnswer')(function* (
  registry: AtomRegistry.AtomRegistry,
  input: DrillAnswerInput,
) {
  const { key, view, step, answer } = input;
  const sessionId = view.session_id;
  if (sessionId === null) return;
  const service = yield* PhraseDrillService;
  const answered = yield* service
    .answer({
      sessionId,
      item: step.item,
      step: step.step,
      tryNumber: step.try_number,
      answer,
    })
    .pipe(
      Effect.tapError((failure) =>
        Effect.sync(() => toast.danger(ipcFailureMessage(failure, ANSWER_FAILED))),
      ),
    );
  const advanced: PhraseDrillView = {
    ...view,
    next: answered.next,
    attempts: [
      ...view.attempts,
      { item: step.item, step: step.step, try_number: step.try_number, passed: answered.passed },
    ],
  };
  const isFinished = answered.next === null;
  const fresh = isFinished
    ? yield* service.start(sessionId).pipe(Effect.orElseSucceed(() => advanced))
    : advanced;
  registry.set(drillRunAtom(key), {
    view: fresh,
    shown: step.step === 'learn' ? null : { step, answered },
  });
  if (isFinished) yield* Reactivity.invalidate(PHRASE_DRILLS);
});

export const submitDrillAnswerAtom = Atom.keepAlive(
  phraseDrillRuntime.fn(
    Effect.fn('submitDrillAnswer')(function* (input: DrillAnswerInput, get: Atom.FnContext) {
      yield* saveDrillAnswer(get.registry, input);
    }),
  ),
);

export type RetryInput = { readonly key: DrillKey; readonly sessionId: number };

export const retryDrillAtom = Atom.keepAlive(
  phraseDrillRuntime.fn(
    Effect.fn('retryDrill')(function* (input: RetryInput, get: Atom.FnContext) {
      const service = yield* PhraseDrillService;
      const view = yield* service
        .retry(input.sessionId)
        .pipe(
          Effect.tapError((failure) =>
            Effect.sync(() => toast.danger(ipcFailureMessage(failure, RETRY_FAILED))),
          ),
        );
      get.registry.set(drillRunAtom(input.key), { view, shown: null });
    }),
  ),
);

export function showNextStep(registry: AtomRegistry.AtomRegistry, key: DrillKey) {
  registry.update(drillRunAtom(key), (run) => (run === null ? run : { ...run, shown: null }));
}
