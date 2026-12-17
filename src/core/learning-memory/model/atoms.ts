import { Data, Effect, Stream } from 'effect';
import { Atom, Reactivity } from 'effect/reactivity';
import { LearningMemoryService } from '../services/learning-memory-service';
import { ReviewRunService } from '../services/review-run-service';
import type { LearningItemRef } from '../types';
import { runtime } from './runtime';

export const LEARNING_MEMORY = ['learning-memory'];

class EvidenceKey extends Data.Class<LearningItemRef> {}

export function evidenceKey(ref: LearningItemRef): LearningItemRef {
  return new EvidenceKey(ref);
}

export const learningMemoryAtom = runtime
  .atom(
    Effect.gen(function* () {
      const service = yield* LearningMemoryService;
      return yield* service.read;
    }),
  )
  .pipe(Atom.runtime.withReactivity(LEARNING_MEMORY));

export const openedLearningMemoryAtom = runtime
  .atom(
    Effect.gen(function* () {
      const service = yield* LearningMemoryService;
      return yield* service.open;
    }),
  )
  .pipe(Atom.runtime.withReactivity(LEARNING_MEMORY));

export const memoryUsageEvidenceAtom = Atom.family((ref: LearningItemRef) =>
  runtime
    .atom(
      Effect.gen(function* () {
        const service = yield* LearningMemoryService;
        return yield* service.usageEvidence(ref);
      }),
    )
    .pipe(Atom.runtime.withReactivity(LEARNING_MEMORY)),
);

export const activeReviewRunAtom = runtime
  .atom(
    Effect.gen(function* () {
      const service = yield* ReviewRunService;
      return yield* service.active;
    }),
  )
  .pipe(Atom.runtime.withReactivity(LEARNING_MEMORY));

export const memoryTranslationsAtom = runtime.atom(
  Effect.flatMap(LearningMemoryService, (service) =>
    Stream.runForEach(service.translated, () => Reactivity.invalidate(LEARNING_MEMORY)),
  ),
);
