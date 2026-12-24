import { Effect } from 'effect';
import { Atom } from 'effect/reactivity';
import { ProgressService } from '../services/progress-service';
import { runtime } from './runtime';

const PROGRESS = ['progress'];

export const progressAtom = runtime
  .atom(
    Effect.gen(function* () {
      const service = yield* ProgressService;
      return yield* service.progress;
    }),
  )
  .pipe(Atom.runtime.withReactivity(PROGRESS));

export const setPaceTargetAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('setPaceTarget')(function* (wordsPerMinute: number) {
      const service = yield* ProgressService;
      yield* service.setPaceTarget(wordsPerMinute);
    }),
    { reactivityKeys: PROGRESS },
  ),
);
