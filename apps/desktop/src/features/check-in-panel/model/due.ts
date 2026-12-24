import { Effect, Option } from 'effect';
import { AsyncResult, Atom, AtomRegistry } from 'effect/reactivity';
import { resetCapture } from '@/core/answer-capture';
import { finishCheckInAtom } from '@/core/check-in';
import { ipcFailureMessage } from '@/core/ipc';
import {
  LEARNING_MEMORY,
  type LearningItemRef,
  learningMemoryAtom,
  learningMemoryRuntime,
  type RecallResult,
  ReviewRunService,
} from '@/core/learning-memory';
import { dueKey, nextDueItem } from '../helpers/due-pick';
import { answerWatcher } from './answer';

const ASK_FAILED = 'Could not open the review. Please try again.';
const SAVE_FAILED = 'Could not save your answer. Please try again.';

export type DueQuestion = {
  readonly runId: number;
  readonly ref: LearningItemRef;
  readonly cue: string;
};

export const dueQuestionAtom = Atom.keepAlive(Atom.make<DueQuestion | null>(null));

export const dueResultAtom = Atom.keepAlive(Atom.make<RecallResult | null>(null));

export const dueAnsweredAtom = Atom.keepAlive(Atom.make<readonly string[]>([]));

export const dueTotalAtom = Atom.keepAlive(Atom.make(0));

export const dueErrorAtom = Atom.keepAlive(Atom.make(''));

export const dueFinishedAtom = Atom.keepAlive(Atom.make(false));

const askDueAtom = Atom.keepAlive(
  learningMemoryRuntime.fn(
    Effect.fn('askDueItem')(function* (_: undefined, get: Atom.FnContext) {
      const { registry } = get;
      registry.set(dueResultAtom, null);
      registry.set(dueQuestionAtom, null);
      registry.set(dueErrorAtom, '');
      registry.set(dueFinishedAtom, false);
      const memory = yield* AtomRegistry.getResult(registry, learningMemoryAtom, {
        suspendOnWaiting: true,
      }).pipe(Effect.catch(() => Effect.sync(() => null)));
      if (memory === null) {
        registry.set(dueErrorAtom, ASK_FAILED);
        return;
      }
      const ref = nextDueItem(memory, registry.get(dueAnsweredAtom));
      if (ref === undefined) {
        registry.set(dueFinishedAtom, true);
        return;
      }
      if (registry.get(dueAnsweredAtom).length === 0) registry.set(dueTotalAtom, memory.due_count);
      const runs = yield* ReviewRunService;
      const run = yield* runs.startItem(ref).pipe(
        Effect.map(Option.fromNullOr),
        Effect.catch((failure) =>
          Effect.sync(() => {
            registry.set(dueErrorAtom, ipcFailureMessage(failure, ASK_FAILED));
            return Option.none();
          }),
        ),
      );
      if (Option.isNone(run)) return;
      const item = run.value.items.find(
        (candidate) => candidate.item_type === ref.itemType && candidate.item_id === ref.itemId,
      );
      registry.set(dueQuestionAtom, {
        runId: run.value.run_id,
        ref,
        cue: item?.cue ?? '',
      });
    }),
  ),
);

export function startDue(registry: AtomRegistry.AtomRegistry) {
  registry.set(dueAnsweredAtom, []);
  registry.set(askDueAtom, undefined);
}

export function askNextDue(registry: AtomRegistry.AtomRegistry) {
  registry.set(askDueAtom, undefined);
}

const answerDueAtom = Atom.keepAlive(
  learningMemoryRuntime.fn(
    Effect.fn('answerDueItem')(function* (transcript: string, get: Atom.FnContext) {
      const { registry } = get;
      const question = registry.get(dueQuestionAtom);
      if (question === null || registry.get(dueResultAtom) !== null) return;
      const runs = yield* ReviewRunService;
      function report(failure: Parameters<typeof ipcFailureMessage>[0]) {
        return Effect.sync(() =>
          registry.set(dueErrorAtom, ipcFailureMessage(failure, SAVE_FAILED)),
        );
      }
      registry.set(dueErrorAtom, '');
      const saved = yield* runs.submit({ ...question.ref, runId: question.runId, transcript }).pipe(
        Effect.map(Option.some),
        Effect.catch((failure) => Effect.as(report(failure), Option.none())),
      );
      resetCapture(registry);
      if (Option.isNone(saved)) return;
      registry.set(dueResultAtom, saved.value);
      registry.update(dueAnsweredAtom, (answered) => [...answered, dueKey(question.ref)]);
      registry.set(finishCheckInAtom, undefined);
      yield* runs.finish(question.runId).pipe(Effect.catch(report));
    }),
    { reactivityKeys: LEARNING_MEMORY },
  ),
);

export const leaveDueAtom = Atom.keepAlive(
  learningMemoryRuntime.fn(
    Effect.fn('leaveDue')(function* (_: undefined, get: Atom.FnContext) {
      const { registry } = get;
      const question = registry.get(dueQuestionAtom);
      const wasAnswered = registry.get(dueResultAtom) !== null;
      registry.set(dueQuestionAtom, null);
      registry.set(dueResultAtom, null);
      if (question === null || wasAnswered) return;
      const runs = yield* ReviewRunService;
      yield* runs
        .finish(question.runId)
        .pipe(
          Effect.catch((failure) =>
            Effect.sync(() => registry.set(dueErrorAtom, ipcFailureMessage(failure, SAVE_FAILED))),
          ),
        );
    }),
    { reactivityKeys: LEARNING_MEMORY },
  ),
);

export const dueWatcherAtom = answerWatcher((registry, transcript) => {
  registry.set(answerDueAtom, transcript);
});

export const dueRemainingAtom = Atom.make((get): boolean => {
  const memory = Option.getOrNull(AsyncResult.value(get(learningMemoryAtom)));
  return memory !== null && nextDueItem(memory, get(dueAnsweredAtom)) !== undefined;
});
