import { expect, it } from 'bun:test';
import { Effect, Layer } from 'effect';
import { AtomRegistry, Reactivity } from 'effect/reactivity';
import { Ipc, IpcDecodeError, IpcError } from '@/core/ipc';
import { progressAtom, setPaceTargetAtom } from '../model/atoms';
import { runtime } from '../model/runtime';
import { ProgressService } from '../services/progress-service';

const WEEKS = 8;
const gaps = Array.from({ length: WEEKS }, () => null);

const progress = {
  week_starts: ['2026-09-14', '2026-09-21', '2026-09-28', '2026-10-05'].concat([
    '2026-10-12',
    '2026-10-19',
    '2026-10-26',
    '2026-11-02',
  ]),
  mistakes: {
    per_100_words: [4.5, null, 3, null, null, null, null, 2],
    improved: null,
    recurring: {
      title: 'Articles',
      earlier_per_100_words: 1.5,
      recent_per_100_words: 1,
      weeks_seen: 3,
      example: { said: 'I have car', more_natural: 'I have a car', date: '2026-11-03' },
      after: null,
    },
  },
  own_speech: { per_week: gaps, latest: [{ phrase: 'figure out', date: '2026-11-03' }] },
  habits: [{ word: 'really', per_100_words: gaps }],
  crutches: [],
  connectors: [],
  speaking: { minutes: gaps, average_answer_words: gaps },
  pace: {
    per_week: [null, null, null, null, null, 82, 85, 89],
    conversations: [{ session_id: 7, date: '2026-11-03', words_per_minute: 87 }],
    recent: 87,
    target: 120,
    is_below_target: true,
  },
};

function makeRegistry(answer: unknown) {
  const calls: string[] = [];
  const sent: unknown[] = [];
  const ipc = Layer.succeed(Ipc, {
    invoke: (command, args) =>
      Effect.suspend((): Effect.Effect<unknown, IpcError | IpcDecodeError> => {
        calls.push(command);
        if (command === 'set_pace_target') {
          sent.push(args);
          return Effect.succeed(null);
        }
        if (command !== 'get_progress') {
          return Effect.fail(new IpcDecodeError({ command, cause: 'unexpected command' }));
        }
        return answer instanceof IpcError ? Effect.fail(answer) : Effect.succeed(answer);
      }),
  });
  const registry = AtomRegistry.make({
    initialValues: [
      [
        runtime.layer,
        ProgressService.layer.pipe(Layer.provide(ipc), Layer.provideMerge(Reactivity.layer)),
      ],
    ],
  });
  return { registry, calls, sent };
}

it('reads the weekly progress from Rust and keeps empty weeks as gaps', async () => {
  const { registry, calls } = makeRegistry(progress);

  const result = await Effect.runPromise(AtomRegistry.getResult(registry, progressAtom));

  expect(result.mistakes.per_100_words).toEqual(progress.mistakes.per_100_words);
  expect(result.mistakes.recurring?.title).toBe('Articles');
  expect(calls).toEqual(['get_progress']);
});

it('rejects an answer that is not the generated shape', async () => {
  const { registry } = makeRegistry({ ...progress, mistakes: { per_100_words: 'many' } });

  const failure = await Effect.runPromise(
    Effect.flip(AtomRegistry.getResult(registry, progressAtom)),
  );

  expect(failure).toBeInstanceOf(IpcDecodeError);
});

it('fails with the IPC error when the progress cannot be read', async () => {
  const error = new IpcError({
    code: 'database_error',
    message: 'Could not read your progress saved on this Mac. Please retry.',
  });
  const { registry } = makeRegistry(error);

  const failure = await Effect.runPromise(
    Effect.flip(AtomRegistry.getResult(registry, progressAtom)),
  );

  expect(failure).toBe(error);
});

it('reads the pace against the target and re-reads progress after a new target is saved', async () => {
  const { registry, calls, sent } = makeRegistry(progress);
  const unmount = registry.mount(progressAtom);
  const result = await Effect.runPromise(AtomRegistry.getResult(registry, progressAtom));

  registry.set(setPaceTargetAtom, 100);
  await Effect.runPromise(
    AtomRegistry.getResult(registry, setPaceTargetAtom, { suspendOnWaiting: true }),
  );
  await Effect.runPromise(
    AtomRegistry.getResult(registry, progressAtom, { suspendOnWaiting: true }),
  );
  unmount();

  expect(result.pace.recent).toBe(87);
  expect(result.pace.is_below_target).toBe(true);
  expect(sent).toEqual([{ wordsPerMinute: 100 }]);
  expect(calls).toEqual(['get_progress', 'set_pace_target', 'get_progress']);
});
