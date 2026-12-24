import { expect, it } from 'bun:test';
import { Effect, Layer, Stream } from 'effect';
import { AtomRegistry, Reactivity } from 'effect/reactivity';
import { Ipc, IpcError, IpcEvents } from '@/core/ipc';
import { checkFailureAtom, draftAtom, stageAtom } from '../model/atoms';
import { cancelCheck, checkMessageAtom } from '../model/run';
import { runtime } from '../model/runtime';
import { WorkWritingService } from '../services/work-writing-service';

const SITUATION = {
  kind: 'slack_reply',
  from: 'Dana',
  message: 'Can you look at the deploy?',
  context: 'The deploy failed this morning.',
  ask: 'Reply to Dana.',
} as const;

const SIGNED_OUT = 'Claude Code is signed out. Sign in again and retry.';

function makeRegistry() {
  const ipc = Layer.succeed(Ipc, {
    invoke: () =>
      Effect.fail(new IpcError({ code: 'unavailable', message: SIGNED_OUT })).pipe(
        Effect.delay('60 millis'),
      ),
  });
  const events = Layer.succeed(IpcEvents, {
    listen: <A>() => Stream.empty as unknown as Stream.Stream<A>,
    listenAll: () => Stream.empty,
  });
  return AtomRegistry.make({
    defaultIdleTTL: 20,
    initialValues: [
      [
        runtime.layer,
        WorkWritingService.layer.pipe(
          Layer.provide(Layer.merge(ipc, events)),
          Layer.provideMerge(Reactivity.layer),
        ),
      ],
    ],
  });
}

async function waitFor(check: () => boolean): Promise<void> {
  for (let attempt = 0; attempt < 200 && !check(); attempt += 1) await Bun.sleep(2);
}

it('returns to the kept draft with the reason after the write step that started the check unmounts', async () => {
  const registry = makeRegistry();
  registry.mount(stageAtom);
  registry.set(stageAtom, { tag: 'write', kind: 'slack_reply', offset: 0, situation: SITUATION });
  const writeStep = [
    registry.mount(checkMessageAtom),
    registry.mount(draftAtom),
    registry.mount(checkFailureAtom),
  ];
  registry.set(draftAtom, 'I will look at it now.');

  registry.set(checkMessageAtom, { situation: SITUATION, draft: 'I will look at it now.' });
  expect(registry.get(stageAtom).tag).toBe('checking');
  for (const unmount of writeStep) unmount();
  await waitFor(() => registry.get(stageAtom).tag !== 'checking');

  expect(registry.get(stageAtom).tag).toBe('write');
  expect(registry.get(draftAtom)).toBe('I will look at it now.');
  expect(registry.get(checkFailureAtom)).toBe(SIGNED_OUT);
});

it('cancels a running check back to the kept draft and ignores its late result', async () => {
  const registry = makeRegistry();
  registry.mount(stageAtom);
  registry.mount(draftAtom);
  registry.set(stageAtom, { tag: 'write', kind: 'slack_reply', offset: 0, situation: SITUATION });
  registry.set(draftAtom, 'I will look at it now.');

  registry.set(checkMessageAtom, { situation: SITUATION, draft: 'I will look at it now.' });
  cancelCheck(registry);
  await Bun.sleep(100);

  expect(registry.get(stageAtom).tag).toBe('write');
  expect(registry.get(draftAtom)).toBe('I will look at it now.');
  expect(registry.get(checkFailureAtom)).toBeNull();
});
