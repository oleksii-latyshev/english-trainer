import { Effect } from 'effect';
import { Atom } from 'effect/reactivity';
import { ModelAnswerService } from '../services/model-answer-service';
import type { AnswerTopic, GapOutcome } from '../types';
import { runtime } from './runtime';

const MODEL_ANSWER = ['model-answer'];

const POLL_SECONDS = 4;

export const modelAnswerAtom = Atom.keepAlive(
  runtime
    .atom(Effect.flatMap(ModelAnswerService, (service) => service.today))
    .pipe(Atom.runtime.withReactivity(MODEL_ANSWER)),
);

export const prepareModelAnswerAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('prepareModelAnswer')(function* (topic: AnswerTopic, get: Atom.FnContext) {
      const service = yield* ModelAnswerService;
      yield* service.prepare(topic).pipe(Effect.ignore);
      get.registry.refresh(modelAnswerAtom);
    }),
  ),
);

export const pollModelAnswerAtom = runtime.atom((get) =>
  Effect.sleep(`${POLL_SECONDS} seconds`).pipe(
    Effect.andThen(Effect.sync(() => get.registry.refresh(modelAnswerAtom))),
    Effect.forever,
  ),
);

type GapAttempt = { readonly index: number; readonly typed: string };

export type GapCheckRequest = {
  readonly attempts: readonly GapAttempt[];
  readonly onChecked: (outcomes: ReadonlyMap<number, GapOutcome>) => void;
};

export const checkGapsAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('checkGaps')(function* (request: GapCheckRequest, get: Atom.FnContext) {
      const service = yield* ModelAnswerService;
      const outcomes = new Map<number, GapOutcome>();
      for (const attempt of request.attempts) {
        const result = yield* service.checkGap(attempt.index, attempt.typed);
        outcomes.set(attempt.index, { ...result, typed: attempt.typed });
      }
      request.onChecked(outcomes);
      get.registry.refresh(modelAnswerAtom);
    }),
  ),
);
