import { Effect } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import { ipcFailureMessage } from '@/core/ipc';
import {
  type InputKind,
  type LockInCard,
  type LockInResult,
  type LockInView,
  MISTAKES,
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

export const saveLockInAnswer = Effect.fn('saveLockInAnswer')(function* (
  registry: AtomRegistry.AtomRegistry,
  answer: LockInAnswer,
) {
  const service = yield* MistakesService;
  const answered = yield* service
    .answerLockIn(answer.lockInId, answer.answer, answer.input)
    .pipe(
      Effect.tapError((failure) =>
        Effect.sync(() => toast.danger(ipcFailureMessage(failure, ANSWER_FAILED))),
      ),
    );
  registry.set(lockInRunAtom(answer.sessionId), {
    view: answered.view,
    shown: { card: answer.card, result: answered.result },
  });
});

export const submitLockInAnswerAtom = mistakesRuntime.fn(
  Effect.fn('submitLockInAnswer')(function* (answer: LockInAnswer, get: Atom.FnContext) {
    yield* saveLockInAnswer(get.registry, answer);
  }),
  { reactivityKeys: MISTAKES },
);

export function showNextCard(registry: AtomRegistry.AtomRegistry, sessionId: number) {
  registry.update(lockInRunAtom(sessionId), (run) =>
    run === null ? run : { ...run, shown: null },
  );
}
