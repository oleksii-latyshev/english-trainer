import { expect, it } from 'bun:test';
import { Effect, Layer, Option } from 'effect';
import { AtomRegistry, Reactivity } from 'effect/reactivity';
import { Ipc, IpcDecodeError, IpcError, type NotionStatus } from '@/core/ipc';
import {
  connectNotionAtom,
  disconnectNotionAtom,
  notionFailureAtom,
  notionStatusAtom,
  notionTokenDraftAtom,
} from '../model/atoms';
import { runtime } from '../model/runtime';
import { NotionService } from '../services/notion-service';

const DISCONNECTED: NotionStatus = {
  connected: false,
  folder_title: null,
  workspace_name: null,
  last_synced_at_ms: null,
  last_error: null,
  is_syncing: false,
};

function makeRegistry() {
  let status = DISCONNECTED;
  const calls: Array<{ readonly command: string; readonly args: unknown }> = [];
  const ipc = Layer.succeed(Ipc, {
    invoke: (command, args) =>
      Effect.suspend((): Effect.Effect<unknown, IpcError | IpcDecodeError> => {
        calls.push({ command, args });
        switch (command) {
          case 'get_notion_status':
            return Effect.succeed(status);
          case 'connect_notion':
            if (Reflect.get(args ?? {}, 'token') === 'bad') {
              return Effect.fail(
                new IpcError({ code: 'unauthorized', message: 'The token no longer works.' }),
              );
            }
            status = { ...DISCONNECTED, connected: true, folder_title: 'English' };
            return Effect.succeed(null);
          case 'disconnect_notion':
            status = DISCONNECTED;
            return Effect.succeed(null);
          default:
            return Effect.fail(new IpcDecodeError({ command, cause: 'unexpected command' }));
        }
      }),
  });
  const layer = NotionService.layer.pipe(Layer.provide(ipc), Layer.provideMerge(Reactivity.layer));
  const registry = AtomRegistry.make({ initialValues: [[runtime.layer, layer]] });
  registry.mount(notionStatusAtom);
  registry.mount(notionFailureAtom);
  return { registry, calls };
}

function settledStatus(registry: AtomRegistry.AtomRegistry) {
  return Effect.runPromise(
    AtomRegistry.getResult(registry, notionStatusAtom, { suspendOnWaiting: true }),
  );
}

async function connectAndSettle(registry: AtomRegistry.AtomRegistry, token: string) {
  registry.set(connectNotionAtom, token);
  await Effect.runPromiseExit(AtomRegistry.getResult(registry, connectNotionAtom));
}

it('connects with the typed token, clears it and refreshes the status', async () => {
  const { registry, calls } = makeRegistry();
  await settledStatus(registry);
  registry.set(notionTokenDraftAtom, 'ntn_token');

  await connectAndSettle(registry, 'ntn_token');

  expect(calls.find((call) => call.command === 'connect_notion')?.args).toEqual({
    token: 'ntn_token',
  });
  expect(await settledStatus(registry)).toMatchObject({ connected: true });
  expect(registry.get(notionTokenDraftAtom)).toBe('');
});

it('keeps the typed token and reports why connecting failed', async () => {
  const { registry } = makeRegistry();
  registry.set(notionTokenDraftAtom, 'bad');

  await connectAndSettle(registry, 'bad');

  const failure = registry.get(notionFailureAtom);
  expect(Option.isSome(failure) && failure.value).toMatchObject({ code: 'unauthorized' });
  expect(registry.get(notionTokenDraftAtom)).toBe('bad');
  expect(await settledStatus(registry)).toMatchObject({ connected: false });
});

it('disconnects and refreshes the status', async () => {
  const { registry } = makeRegistry();
  await connectAndSettle(registry, 'ntn_token');

  registry.set(disconnectNotionAtom, undefined);
  await Effect.runPromise(AtomRegistry.getResult(registry, disconnectNotionAtom));

  expect(await settledStatus(registry)).toMatchObject({ connected: false });
});
