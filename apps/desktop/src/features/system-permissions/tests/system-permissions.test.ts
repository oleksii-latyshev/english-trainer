import { expect, it } from 'bun:test';
import { Effect, Layer } from 'effect';
import { AtomRegistry } from 'effect/reactivity';
import { Ipc } from '@/core/ipc';
import { systemPermissionsAtom } from '../model/atoms';
import { runtime } from '../model/runtime';
import { SystemPermissionsService } from '../services/system-permissions-service';

function makeRegistry(answers: unknown[]) {
  const ipc = Layer.succeed(Ipc, { invoke: () => Effect.sync(() => answers.shift()) });
  const registry = AtomRegistry.make({
    initialValues: [[runtime.layer, SystemPermissionsService.layer.pipe(Layer.provide(ipc))]],
  });
  registry.mount(systemPermissionsAtom);
  return registry;
}

function read(registry: AtomRegistry.AtomRegistry) {
  return Effect.runPromise(
    AtomRegistry.getResult(registry, systemPermissionsAtom, { suspendOnWaiting: true }),
  );
}

const NOTHING_ASKED = {
  microphone: 'not_asked',
  notifications: 'not_asked',
  focus: 'not_asked',
  accessibility: 'not_allowed',
};

it('reads the states again after the learner changes one in System Settings', async () => {
  const registry = makeRegistry([NOTHING_ASKED, { ...NOTHING_ASKED, microphone: 'allowed' }]);
  expect((await read(registry))?.microphone).toBe('not_asked');

  registry.refresh(systemPermissionsAtom);

  expect((await read(registry))?.microphone).toBe('allowed');
});

it('has no permissions to show outside macOS', async () => {
  expect(await read(makeRegistry([null]))).toBeNull();
});
