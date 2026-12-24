import { Effect } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import { ipcFailureMessage } from '@/core/ipc';
import {
  type InputKind,
  type LockInAnswered,
  type LockInCard,
  type LockInResult,
  type LockInView,
  MISTAKES,
  type MistakesFailure,
  MistakesService,
  mistakesRuntime,
} from '@/core/mistakes';
import { toast } from '@/shared/ui/toast';

const ANSWER_FAILED = 'Could not save your answer. Please try again.';

export type LockInShown = { readonly card: LockInCard; readonly result: LockInResult };

export type LockInRun = { readonly view: LockInView; readonly shown: LockInShown | null };

export const lockInRunAtom = Atom.family((_sessionId: number) => Atom.make<LockInRun | null>(null));

export const lockInLoadAtom = Atom.family((sessionId: number) =>
  mistakesRuntime.atom((get) =>
    Effect.gen(function* () {
      const service = yield* MistakesService;
      const view = yield* service.startLockIn(sessionId);
      get.registry.set(lockInRunAtom(sessionId), { view, shown: null });
      return view;
    }),
  ),
);

export type LockInAnswer = {
  readonly sessionId: number;
  readonly lockInId: number;
  readonly card: LockInCard;
  readonly answer: string;
  readonly input: InputKind;
};

function showOutcome(
  registry: AtomRegistry.AtomRegistry,
  sessionId: number,
  card: LockInCard,
  answered: LockInAnswered,
) {
  registry.set(lockInRunAtom(sessionId), {
    view: answered.view,
    shown: { card, result: answered.result },
  });
}

function reportFailure<A>(effect: Effect.Effect<A, MistakesFailure>) {
  return effect.pipe(
    Effect.tapError((failure) =>
      Effect.sync(() => toast.danger(ipcFailureMessage(failure, ANSWER_FAILED))),
    ),
  );
}

export const saveLockInAnswer = Effect.fn('saveLockInAnswer')(function* (
  registry: AtomRegistry.AtomRegistry,
  answer: LockInAnswer,
) {
  const service = yield* MistakesService;
  const answered = yield* reportFailure(
    service.answerLockIn(answer.lockInId, answer.answer, answer.input),
  );
  showOutcome(registry, answer.sessionId, answer.card, answered);
});

export type LockInShowRequest = Omit<LockInAnswer, 'answer' | 'input'>;

export const submitLockInAnswerAtom = Atom.keepAlive(
  mistakesRuntime.fn(
    Effect.fn('submitLockInAnswer')(function* (answer: LockInAnswer, get: Atom.FnContext) {
      yield* saveLockInAnswer(get.registry, answer);
    }),
    { reactivityKeys: MISTAKES },
  ),
);

export const showLockInAnswerAtom = Atom.keepAlive(
  mistakesRuntime.fn(
    Effect.fn('showLockInAnswer')(function* (request: LockInShowRequest, get: Atom.FnContext) {
      const service = yield* MistakesService;
      const answered = yield* reportFailure(service.showLockInAnswer(request.lockInId));
      showOutcome(get.registry, request.sessionId, request.card, answered);
    }),
    { reactivityKeys: MISTAKES },
  ),
);

export function showNextCard(registry: AtomRegistry.AtomRegistry, sessionId: number) {
  registry.update(lockInRunAtom(sessionId), (run) =>
    run === null ? run : { ...run, shown: null },
  );
}
