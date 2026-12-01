import { Effect } from 'effect';
import { Atom, type AtomRegistry, Reactivity } from 'effect/reactivity';
import {
  capturedTranscript,
  captureStateAtom,
  captureView,
  resetCapture,
  startListening,
  stopListening,
  transcribeAgain,
} from '@/core/answer-capture';
import { ipcFailureMessage } from '@/core/ipc';
import {
  type RehearsalResult,
  SAY_BETTER,
  SayBetterService,
  sayBetterRuntime,
} from '@/core/say-better';
import { toast } from '@/shared/ui/toast';
import type { RehearsePass } from '../helpers/rehearse-blanks';
import { betterOutcome, cardKey, type RehearseOutcome } from '../helpers/rehearse-copy';
import type { SpokenView } from '../types';

const ANSWER_FAILED = 'Could not check your answer. Please try again.';
const LAST_PASS = 3;

type RehearseState = {
  readonly index: number;
  readonly pass: RehearsePass;
  readonly isPeeking: boolean;
  readonly result: RehearsalResult | null;
  readonly outcomes: Readonly<Record<string, RehearseOutcome>>;
};

type SpokenTarget = {
  readonly sessionId: number;
  readonly sequence: number;
  readonly pass: RehearsePass;
};

const INITIAL: RehearseState = {
  index: 0,
  pass: 1,
  isPeeking: false,
  result: null,
  outcomes: {},
};

export const rehearsalRunAtom = Atom.family((sessionId: number | null) =>
  sayBetterRuntime.atom(
    Effect.flatMap(SayBetterService, (service) => service.startRehearsal(sessionId)),
  ),
);

export const rehearsalOfferAtom = sayBetterRuntime
  .atom(Effect.flatMap(SayBetterService, (service) => service.startRehearsal(null)))
  .pipe(Atom.runtime.withReactivity(SAY_BETTER));

export const rehearseStateAtom = Atom.make<RehearseState>(INITIAL);

const spokenTargetAtom = Atom.keepAlive(Atom.make<SpokenTarget | null>(null));

const transcriptAtom = Atom.make((get): string => capturedTranscript(get(captureStateAtom)));

function targetKey(target: SpokenTarget): string {
  return `${cardKey(target)}:${target.pass}`;
}

export function startRehearseSpoken(registry: AtomRegistry.AtomRegistry, target: SpokenTarget) {
  registry.set(spokenTargetAtom, target);
  resetCapture(registry);
  startListening(registry, { mode: 'manual', discardPreRoll: false });
}

export function stopRehearseSpoken(registry: AtomRegistry.AtomRegistry) {
  stopListening(registry);
}

export function retryRehearseTranscription(registry: AtomRegistry.AtomRegistry) {
  transcribeAgain(registry);
}

export function cancelRehearseSpoken(registry: AtomRegistry.AtomRegistry) {
  if (registry.get(spokenTargetAtom) === null) return;
  registry.set(spokenTargetAtom, null);
  resetCapture(registry);
}

const answerPass = Effect.fn('answerRehearsalPass')(function* (
  registry: AtomRegistry.AtomRegistry,
  target: SpokenTarget,
  transcript: string,
) {
  const service = yield* SayBetterService;
  const state = registry.get(rehearseStateAtom);
  const peeked = state.isPeeking;
  const result = yield* service
    .answerRehearsal({ ...target, transcript, peeked })
    .pipe(
      Effect.tapError((failure) =>
        Effect.sync(() => toast.danger(ipcFailureMessage(failure, ANSWER_FAILED))),
      ),
    );
  const key = cardKey(target);
  const outcomes =
    target.pass === LAST_PASS
      ? {
          ...state.outcomes,
          [key]: betterOutcome(state.outcomes[key], {
            passed: result.passed,
            peeked,
            comesBackInDays: result.comes_back_in_days,
          }),
        }
      : state.outcomes;
  registry.set(rehearseStateAtom, { ...state, result, outcomes });
  if (result.comes_back_in_days !== null) yield* Reactivity.invalidate(SAY_BETTER);
});

export const rehearseEffectsAtom = sayBetterRuntime.atom((get) => {
  const target = get(spokenTargetAtom);
  const transcript = get(transcriptAtom);
  if (target === null || transcript === '') return Effect.void;
  return answerPass(get.registry, target, transcript).pipe(
    Effect.ignore,
    Effect.ensuring(Effect.sync(() => cancelRehearseSpoken(get.registry))),
  );
});

export const rehearseGuardAtom = Atom.make((get) => {
  get.addFinalizer(() => cancelRehearseSpoken(get.registry));
  return null;
});

export const rehearseSpokenViewAtom = Atom.family((key: string) =>
  Atom.make((get): SpokenView => {
    const target = get(spokenTargetAtom);
    if (target === null) return { tag: 'idle' };
    if (targetKey(target) !== key) return { tag: 'busy' };
    return captureView(get(captureStateAtom));
  }),
);

export function spokenViewKey(target: SpokenTarget): string {
  return targetKey(target);
}

export function peek(registry: AtomRegistry.AtomRegistry) {
  registry.set(rehearseStateAtom, { ...registry.get(rehearseStateAtom), isPeeking: true });
}

export function again(registry: AtomRegistry.AtomRegistry) {
  registry.set(rehearseStateAtom, {
    ...registry.get(rehearseStateAtom),
    isPeeking: false,
    result: null,
  });
}

export function advance(registry: AtomRegistry.AtomRegistry) {
  const state = registry.get(rehearseStateAtom);
  const isLastPass = state.pass === LAST_PASS;
  registry.set(rehearseStateAtom, {
    ...state,
    index: isLastPass ? state.index + 1 : state.index,
    pass: isLastPass ? 1 : ((state.pass + 1) as RehearsePass),
    isPeeking: false,
    result: null,
  });
}
