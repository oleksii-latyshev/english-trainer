import { Effect } from 'effect';
import { Atom } from 'effect/reactivity';
import { ModelAnswerService } from '../services/model-answer-service';
import type { AnswerTopic } from '../types';
import { runtime } from './runtime';

const MODEL_ANSWER = ['model-answer'];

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
