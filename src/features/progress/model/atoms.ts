import { Effect } from 'effect';
import { ProgressService } from '../services/progress-service';
import { runtime } from './runtime';

export const progressAtom = runtime.atom(
  Effect.gen(function* () {
    const service = yield* ProgressService;
    return yield* service.progress;
  }),
);
