import { expect, it } from 'bun:test';
import { Effect, Layer } from 'effect';
import { AtomRegistry } from 'effect/reactivity';
import { Ipc, IpcDecodeError, IpcError } from '@/core/ipc';
import { progressAtom } from '../model/atoms';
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
  speaking: { minutes: gaps, average_answer_words: gaps },
};

function makeRegistry(answer: unknown) {
  const calls: string[] = [];
  const ipc = Layer.succeed(Ipc, {
    invoke: (command) => {
      calls.push(command);
      if (command !== 'get_progress') {
        return Effect.fail(new IpcDecodeError({ command, cause: 'unexpected command' }));
      }
      return answer instanceof IpcError ? Effect.fail(answer) : Effect.succeed(answer);
    },
  });
  const registry = AtomRegistry.make({
    initialValues: [[runtime.layer, ProgressService.layer.pipe(Layer.provide(ipc))]],
  });
  return { registry, calls };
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
