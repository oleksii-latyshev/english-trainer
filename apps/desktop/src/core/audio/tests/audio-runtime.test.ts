import { describe, expect, it } from 'bun:test';
import { Effect, SubscriptionRef } from 'effect';
import { AsyncResult, AtomRegistry } from 'effect/reactivity';
import { microphoneSnapshotAtom } from '../model/atoms';
import { audioRuntime } from '../model/runtime';
import { WarmMicrophone } from '../services/warm-microphone-service';

describe('audio runtime', () => {
  it('shares one warm microphone between atoms and imperative callers', async () => {
    const registry = AtomRegistry.make();
    const unmount = registry.mount(microphoneSnapshotAtom);
    const original = await audioRuntime.runPromise(
      Effect.gen(function* () {
        const warm = yield* WarmMicrophone;
        const before = yield* SubscriptionRef.get(warm.snapshot);
        yield* SubscriptionRef.set(warm.snapshot, { status: 'paused' as const, error: '' });
        return before;
      }),
    );
    await Effect.runPromise(Effect.sleep(20));
    const result = registry.get(microphoneSnapshotAtom);
    unmount();
    await audioRuntime.runPromise(
      Effect.flatMap(WarmMicrophone, (warm) => SubscriptionRef.set(warm.snapshot, original)),
    );
    expect(AsyncResult.isSuccess(result) && result.value.status).toBe('paused');
  });
});
