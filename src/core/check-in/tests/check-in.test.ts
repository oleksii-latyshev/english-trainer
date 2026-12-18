import { expect, it } from 'bun:test';
import { Effect, Layer } from 'effect';
import { AsyncResult, AtomRegistry, Reactivity } from 'effect/reactivity';
import { Ipc, type IpcDecodeError, IpcError, IpcEvents } from '@/core/ipc';
import { CHECK_IN, checkInOverviewAtom, saveCheckInSettingsAtom } from '../model/atoms';
import { runtime } from '../model/runtime';
import { CheckInService } from '../services/check-in-service';

const SETTINGS = {
  nudges: false,
  per_day: 'sometimes',
  quiet_from_minute: 1140,
  quiet_to_minute: 480,
  weekdays_only: true,
  app_kind_questions: false,
  card: false,
};

function makeRegistry(reject = false) {
  const calls: Array<{ command: string; args: unknown }> = [];
  let stored: unknown = SETTINGS;
  const ipc = Layer.succeed(Ipc, {
    invoke: (command, args) =>
      Effect.suspend((): Effect.Effect<unknown, IpcError | IpcDecodeError> => {
        calls.push({ command, args });
        if (command === 'get_check_in_overview') {
          return Effect.succeed({
            settings: stored,
            construction: { id: 'a', text: 'A …', meaning: 'm', when: 'w', example: 'e' },
            phrase_of_hour: {
              hour: 14,
              phrase: 'A …',
              meaning: 'm',
              when: null,
              example: null,
              source: 'construction',
              position: 0,
              of: 0,
            },
            focus: null,
            snoozed_until_ms: null,
            prompt_status: { kind: 'on' },
            self_talk_question: null,
          });
        }
        if (reject) {
          return Effect.fail(new IpcError({ code: 'invalid_request', message: 'Out of range.' }));
        }
        stored = Reflect.get(args ?? {}, 'settings');
        return Effect.succeed(stored);
      }),
  });
  const layer = CheckInService.layer.pipe(
    Layer.provide(ipc),
    Layer.provide(IpcEvents.layer),
    Layer.provideMerge(Reactivity.layer),
  );
  const registry = AtomRegistry.make({ initialValues: [[runtime.layer, layer]] });
  registry.mount(checkInOverviewAtom);
  return { registry, calls };
}

async function settled<A, E>(
  registry: AtomRegistry.AtomRegistry,
  atom: Parameters<typeof registry.get>[0] & { _A?: never },
) {
  for (let attempt = 0; attempt < 200; attempt += 1) {
    const value = registry.get(atom) as AsyncResult.AsyncResult<A, E>;
    if (!AsyncResult.isWaiting(value) && !AsyncResult.isInitial(value)) return value;
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
  throw new Error('never settled');
}

it('reads the overview and decodes it', async () => {
  const { registry } = makeRegistry();
  const result = await settled(registry, checkInOverviewAtom);
  expect(AsyncResult.isSuccess(result)).toBe(true);
});

it('saves settings and reads the overview again', async () => {
  const { registry, calls } = makeRegistry();
  await settled(registry, checkInOverviewAtom);
  registry.mount(saveCheckInSettingsAtom);
  registry.set(saveCheckInSettingsAtom, { ...SETTINGS, nudges: true } as never);
  await settled(registry, saveCheckInSettingsAtom);
  await new Promise((resolve) => setTimeout(resolve, 30));
  expect(calls.map((call) => call.command)).toEqual([
    'get_check_in_overview',
    'save_check_in_settings',
    'get_check_in_overview',
  ]);
  expect(CHECK_IN).toEqual(['check-in']);
});

it('keeps a rejected save as an error', async () => {
  const { registry } = makeRegistry(true);
  await settled(registry, checkInOverviewAtom);
  registry.mount(saveCheckInSettingsAtom);
  registry.set(saveCheckInSettingsAtom, SETTINGS as never);
  const result = await settled(registry, saveCheckInSettingsAtom);
  expect(AsyncResult.isFailure(result)).toBe(true);
});
