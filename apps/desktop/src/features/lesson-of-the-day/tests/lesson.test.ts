import { expect, it } from 'bun:test';
import { Effect, Layer } from 'effect';
import { AsyncResult, AtomRegistry, Reactivity } from 'effect/reactivity';
import { Ipc, IpcDecodeError, IpcError } from '@/core/ipc';
import {
  completeLessonStepAtom,
  completeWaitingTalk,
  lessonAtom,
  skipLessonStepAtom,
  startLessonAtom,
} from '../model/atoms';
import { runtime } from '../model/runtime';
import { LessonService } from '../services/lesson-service';
import type { LessonView } from '../types';
import { lessonView } from './builders';

type Call = { readonly command: string; readonly args: unknown };

function makeRegistry(initial: LessonView | null) {
  let lesson = initial;
  const calls: Call[] = [];
  const layer = Layer.succeed(Ipc, {
    invoke: (command, args) =>
      Effect.suspend((): Effect.Effect<unknown, IpcError | IpcDecodeError> => {
        calls.push({ command, args });
        switch (command) {
          case 'get_lesson':
            return Effect.succeed(lesson);
          case 'start_lesson':
            lesson =
              lesson ?? lessonView({ current: 'talk', statuses: { fix_yesterday: 'not_needed' } });
            return Effect.succeed(lesson);
          case 'complete_lesson_step':
            lesson = lessonView({
              current: 'debrief',
              sessionId: Number(Reflect.get(args ?? {}, 'sessionId')),
              statuses: { fix_yesterday: 'not_needed', talk: 'done' },
            });
            return Effect.succeed(lesson);
          case 'skip_lesson_step':
            return Effect.fail(new IpcError({ code: 'invalid_request', message: 'Not up next.' }));
          default:
            return Effect.fail(new IpcDecodeError({ command, cause: 'unexpected command' }));
        }
      }),
  });
  const registry = AtomRegistry.make({
    initialValues: [
      [
        runtime.layer,
        LessonService.layer.pipe(Layer.provide(layer), Layer.provideMerge(Reactivity.layer)),
      ],
    ],
  });
  registry.mount(lessonAtom);
  return { registry, calls };
}

type Registry = ReturnType<typeof makeRegistry>['registry'];

function settledLesson(registry: Registry) {
  return Effect.runPromise(
    AtomRegistry.getResult(registry, lessonAtom, { suspendOnWaiting: true }),
  );
}

async function settle(registry: Registry, atom: typeof startLessonAtom) {
  await Effect.runPromiseExit(AtomRegistry.getResult(registry, atom));
}

it('reads no lesson before one is started', async () => {
  const { registry } = makeRegistry(null);
  expect(await settledLesson(registry)).toBeNull();
});

it('starts the lesson, tells the caller and shows the new step', async () => {
  const { registry } = makeRegistry(null);
  await settledLesson(registry);
  let started = 0;

  registry.set(startLessonAtom, () => {
    started += 1;
  });
  await settle(registry, startLessonAtom);

  expect(started).toBe(1);
  expect((await settledLesson(registry))?.current).toBe('talk');
});

it('keeps the lesson in place and reports a refused skip', async () => {
  const { registry } = makeRegistry(lessonView({ current: 'talk' }));
  await settledLesson(registry);

  registry.set(skipLessonStepAtom, 'retell');
  await Effect.runPromiseExit(AtomRegistry.getResult(registry, skipLessonStepAtom));

  expect(AsyncResult.isFailure(registry.get(skipLessonStepAtom))).toBe(true);
  expect((await settledLesson(registry))?.current).toBe('talk');
});

it('counts a finished conversation as the lesson talk when the lesson waits at Talk', async () => {
  const { registry, calls } = makeRegistry(lessonView({ current: 'talk' }));
  await settledLesson(registry);

  expect(completeWaitingTalk(registry, 12)).toBe(true);
  await Effect.runPromiseExit(AtomRegistry.getResult(registry, completeLessonStepAtom));

  expect(calls.find((call) => call.command === 'complete_lesson_step')?.args).toEqual({
    step: 'talk',
    sessionId: 12,
    wordsPerMinute: null,
  });
  expect((await settledLesson(registry))?.current).toBe('debrief');
});

it('leaves a conversation alone when the lesson is not at Talk', async () => {
  const { registry, calls } = makeRegistry(lessonView({ current: 'retell' }));
  await settledLesson(registry);

  expect(completeWaitingTalk(registry, 12)).toBe(false);
  expect(calls.some((call) => call.command === 'complete_lesson_step')).toBe(false);
});

it('leaves a conversation alone when there is no lesson today', async () => {
  const { registry } = makeRegistry(null);
  await settledLesson(registry);
  expect(completeWaitingTalk(registry, 12)).toBe(false);
});
