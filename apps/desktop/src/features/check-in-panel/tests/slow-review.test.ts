import { expect, it } from 'bun:test';
import { Effect, Layer } from 'effect';
import { AtomRegistry, Reactivity } from 'effect/reactivity';
import { CheckInService, checkInRuntime } from '@/core/check-in';
import { findFixesAtom, selfTalkStateAtom } from '../model/self-talk';

const REVIEW_TIME = '60 millis';

const service = {
  selfTalk: () => Effect.succeed({ fixes: [] }).pipe(Effect.delay(REVIEW_TIME)),
  finish: Effect.void,
} as unknown as CheckInService['Service'];

function makeRegistry() {
  return AtomRegistry.make({
    defaultIdleTTL: 20,
    initialValues: [
      [
        checkInRuntime.layer,
        Layer.succeed(CheckInService, service).pipe(Layer.provideMerge(Reactivity.layer)),
      ],
    ],
  });
}

it('finds the fixes of a self-talk when the review takes longer than the idle time', async () => {
  const registry = makeRegistry();
  registry.mount(selfTalkStateAtom);

  registry.set(findFixesAtom, 'I go to office yesterday.');
  await Bun.sleep(150);

  expect(registry.get(selfTalkStateAtom).tag).toBe('done');
});
