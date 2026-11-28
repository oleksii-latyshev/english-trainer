import { Effect } from 'effect';
import { Atom, type AtomRegistry, Reactivity } from 'effect/reactivity';
import { ipcFailureMessage } from '@/core/ipc';
import {
  type AnswerTarget,
  SAY_BETTER,
  type SayBetterResult,
  SayBetterService,
  sayBetterRuntime,
} from '@/core/say-better';
import { toast } from '@/shared/ui/toast';
import { cardKey } from '../helpers/run-copy';

const ANSWER_FAILED = 'Could not check your answer. Please try again.';

export const runAtom = sayBetterRuntime.atom(Effect.flatMap(SayBetterService, (s) => s.start));

export const cursorAtom = Atom.make(0);

export const resultsAtom = Atom.make<Readonly<Record<string, SayBetterResult>>>({});

export const answerCard = Effect.fn('answerSayBetterCard')(function* (
  registry: AtomRegistry.AtomRegistry,
  target: AnswerTarget,
  transcript: string,
) {
  const service = yield* SayBetterService;
  const result = yield* service
    .answer(target, transcript)
    .pipe(
      Effect.tapError((failure) =>
        Effect.sync(() => toast.danger(ipcFailureMessage(failure, ANSWER_FAILED))),
      ),
    );
  registry.set(resultsAtom, { ...registry.get(resultsAtom), [cardKey(target)]: result });
  yield* Reactivity.invalidate(SAY_BETTER);
});
