import { Effect, Option } from 'effect';
import { AsyncResult, Atom, type AtomRegistry } from 'effect/reactivity';
import { ipcFailureMessage, LessonLengthSchema } from '@/core/ipc';
import { withFallback } from '@/shared/schema/with-fallback';
import { toast } from '@/shared/ui/toast';
import { LessonService } from '../services/lesson-service';
import type { LessonFailure, LessonStepId, StepEvidence } from '../types';
import { lengthRuntime, runtime } from './runtime';

const LESSON = ['lesson'];

const LESSON_LENGTH_KEY = 'english_trainer_lesson_length';

const START_FAILED = 'Could not start today’s lesson. Please try again.';
const STEP_FAILED = 'Could not save your place in the lesson. Please try again.';

export const lessonAtom = Atom.keepAlive(
  runtime
    .atom(Effect.flatMap(LessonService, (service) => service.today))
    .pipe(Atom.runtime.withReactivity(LESSON)),
);

function warnAbout<A>(effect: Effect.Effect<A, LessonFailure, never>, message: string) {
  return effect.pipe(
    Effect.tapError((failure) =>
      Effect.sync(() => toast.danger(ipcFailureMessage(failure, message))),
    ),
  );
}

export const lessonLengthAtom = Atom.kvs({
  runtime: lengthRuntime,
  key: LESSON_LENGTH_KEY,
  schema: withFallback(LessonLengthSchema, 'standard'),
  defaultValue: () => 'standard' as const,
  mode: 'sync',
});

export const startLessonAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('startLesson')(function* (onStarted: () => void, get: Atom.FnContext) {
      const service = yield* LessonService;
      yield* warnAbout(service.start(get(lessonLengthAtom)), START_FAILED);
      get.registry.refresh(lessonAtom);
      onStarted();
    }),
  ),
);

export const completeLessonStepAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('completeLessonStep')(function* (evidence: StepEvidence, get: Atom.FnContext) {
      const service = yield* LessonService;
      yield* warnAbout(service.complete(evidence), STEP_FAILED);
      get.registry.refresh(lessonAtom);
    }),
  ),
);

export const skipLessonStepAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('skipLessonStep')(function* (step: LessonStepId, get: Atom.FnContext) {
      const service = yield* LessonService;
      yield* warnAbout(service.skip(step), STEP_FAILED);
      get.registry.refresh(lessonAtom);
    }),
  ),
);

export function completeWaitingTalk(
  registry: AtomRegistry.AtomRegistry,
  sessionId: number,
): boolean {
  const lesson = Option.getOrNull(AsyncResult.value(registry.get(lessonAtom)));
  if (lesson?.current !== 'talk') return false;
  registry.set(completeLessonStepAtom, { step: 'talk', sessionId });
  return true;
}
