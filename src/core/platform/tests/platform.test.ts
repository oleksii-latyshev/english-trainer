import { expect, it } from 'bun:test';
import { Effect, Layer } from 'effect';
import { Ipc, IpcDecodeError } from '@/core/ipc';
import { offersAppleOnDevice, platformWording } from '../helpers/platform-wording';
import { PlatformService } from '../services/platform-service';

function serviceWith(reply: unknown) {
  const ipc = Layer.succeed(Ipc, {
    invoke: (command) =>
      command === 'get_platform'
        ? Effect.succeed(reply)
        : Effect.fail(new IpcDecodeError({ command, cause: 'unexpected command' })),
  });
  return PlatformService.layer.pipe(Layer.provide(ipc));
}

it('decodes the platform reported by Rust', async () => {
  const platform = await Effect.runPromise(
    PlatformService.pipe(
      Effect.flatMap((service) => service.get),
      Effect.provide(serviceWith('windows')),
    ),
  );
  expect(platform).toBe('windows');
});

it('rejects an unknown platform', async () => {
  const failure = await Effect.runPromise(
    PlatformService.pipe(
      Effect.flatMap((service) => service.get),
      Effect.provide(serviceWith('linux')),
      Effect.flip,
    ),
  );
  expect(failure).toBeInstanceOf(IpcDecodeError);
});

it('offers Apple on-device only on a known macOS', () => {
  expect(offersAppleOnDevice('macos')).toBe(true);
  expect(offersAppleOnDevice('windows')).toBe(false);
  expect(offersAppleOnDevice(null)).toBe(false);
});

it('words the device and settings paths per platform and defaults to macOS', () => {
  expect(platformWording('windows').thisDevice).toBe('this computer');
  expect(platformWording('windows').voiceSettingsPath).toContain('Time & language');
  expect(platformWording(null).thisDevice).toBe('this Mac');
});
