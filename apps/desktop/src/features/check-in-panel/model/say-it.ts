import { Effect, Option } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import { resetCapture } from '@/core/answer-capture';
import {
  CHECK_IN,
  type CheckInFailure,
  CheckInService,
  checkInRuntime,
  type SayItInput,
} from '@/core/check-in';
import { ipcFailureMessage } from '@/core/ipc';
import { LEARNING_MEMORY } from '@/core/learning-memory';
import type { SayItState } from '../types';
import { answerWatcher } from './answer';

const LOAD_FAILED = 'Could not write a sentence for you. Please try again.';
const CHECK_FAILED = 'Could not check your sentence. Please try again.';

export const sayItStateAtom = Atom.keepAlive(Atom.make<SayItState>({ tag: 'loading' }));

const loadSayItAtom = Atom.keepAlive(
  checkInRuntime.fn(
    Effect.fn('loadSayIt')(function* (phrase: string | undefined, get: Atom.FnContext) {
      const { registry } = get;
      const service = yield* CheckInService;
      registry.set(sayItStateAtom, { tag: 'loading' });
      resetCapture(registry);
      const prompt = yield* service.nextSayIt(phrase).pipe(
        Effect.map(Option.some),
        Effect.catch((failure) =>
          Effect.sync(() => {
            registry.set(sayItStateAtom, {
              tag: 'failed',
              message: ipcFailureMessage(failure, LOAD_FAILED),
            });
            return Option.none();
          }),
        ),
      );
      if (Option.isNone(prompt)) return;
      registry.set(
        sayItStateAtom,
        prompt.value === null
          ? { tag: 'none' }
          : { tag: 'asking', prompt: prompt.value, error: '' },
      );
    }),
  ),
);

type Submission = { readonly answer: string; readonly input: SayItInput };

const submitSayItAtom = Atom.keepAlive(
  checkInRuntime.fn(
    Effect.fn('submitSayIt')(function* (submission: Submission, get: Atom.FnContext) {
      const { registry } = get;
      const state = registry.get(sayItStateAtom);
      if (state.tag !== 'asking') return;
      const { prompt } = state;
      const service = yield* CheckInService;
      function report(failure: CheckInFailure) {
        return Effect.sync(() =>
          registry.set(sayItStateAtom, {
            tag: 'asking',
            prompt,
            error: ipcFailureMessage(failure, CHECK_FAILED),
          }),
        );
      }
      registry.set(sayItStateAtom, {
        tag: 'checking',
        prompt,
        answer: submission.answer,
        input: submission.input,
      });
      const check = yield* service.answerSayIt(prompt.id, submission.answer, submission.input).pipe(
        Effect.map(Option.some),
        Effect.catch((failure) => Effect.as(report(failure), Option.none())),
      );
      resetCapture(registry);
      if (Option.isNone(check)) return;
      registry.set(sayItStateAtom, { tag: 'done', prompt, check: check.value });
      yield* service.finish.pipe(Effect.catch(() => Effect.void));
    }),
    { reactivityKeys: [...CHECK_IN, ...LEARNING_MEMORY] },
  ),
);

export function startSayIt(registry: AtomRegistry.AtomRegistry, phrase?: string) {
  registry.set(loadSayItAtom, phrase);
}

export function retrySayIt(registry: AtomRegistry.AtomRegistry) {
  const state = registry.get(sayItStateAtom);
  if (state.tag !== 'done') return;
  resetCapture(registry);
  registry.set(sayItStateAtom, { tag: 'asking', prompt: state.prompt, error: '' });
}

export function submitSayItTyped(registry: AtomRegistry.AtomRegistry, answer: string) {
  registry.set(submitSayItAtom, { answer, input: 'typed' });
}

export const sayItWatcherAtom = answerWatcher((registry, transcript) => {
  registry.set(submitSayItAtom, { answer: transcript, input: 'spoken' });
});
