import { Effect, Option } from 'effect';
import { AsyncResult, Atom, type AtomRegistry } from 'effect/reactivity';
import { resetCapture } from '@/core/answer-capture';
import {
  CHECK_IN,
  type CheckInFailure,
  CheckInService,
  checkInOverviewAtom,
  checkInRuntime,
} from '@/core/check-in';
import { ipcFailureMessage } from '@/core/ipc';
import { LEARNING_MEMORY } from '@/core/learning-memory';
import type { ConstructionOutcome } from '../types';
import { answerWatcher } from './answer';

const TRY_FAILED = 'Could not check your sentence. Please try again.';

export const constructionOutcomeAtom = Atom.keepAlive(Atom.make<ConstructionOutcome | null>(null));

export const constructionErrorAtom = Atom.keepAlive(Atom.make(''));

export function startConstruction(registry: AtomRegistry.AtomRegistry) {
  registry.set(constructionOutcomeAtom, null);
  registry.set(constructionErrorAtom, '');
}

const submitConstructionAtom = Atom.keepAlive(
  checkInRuntime.fn(
    Effect.fn('submitConstruction')(function* (
      input: { readonly constructionId: string; readonly sentence: string },
      get: Atom.FnContext,
    ) {
      const { registry } = get;
      const service = yield* CheckInService;
      function report(failure: CheckInFailure) {
        return Effect.sync(() =>
          registry.set(constructionErrorAtom, ipcFailureMessage(failure, TRY_FAILED)),
        );
      }
      registry.set(constructionErrorAtom, '');
      const attempt = yield* service.tryConstruction(input.constructionId, input.sentence).pipe(
        Effect.map(Option.some),
        Effect.catch((failure) => Effect.as(report(failure), Option.none())),
      );
      resetCapture(registry);
      if (Option.isNone(attempt)) return;
      registry.set(constructionOutcomeAtom, { sentence: input.sentence, used: attempt.value.used });
      if (attempt.value.used) yield* service.finish.pipe(Effect.catch(report));
    }),
    { reactivityKeys: [...CHECK_IN, ...LEARNING_MEMORY] },
  ),
);

export const constructionWatcherAtom = answerWatcher((registry, sentence) => {
  const overview = Option.getOrNull(AsyncResult.value(registry.get(checkInOverviewAtom)));
  if (overview !== null) {
    registry.set(submitConstructionAtom, { constructionId: overview.construction.id, sentence });
  }
});
