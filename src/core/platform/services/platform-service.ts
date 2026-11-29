import { Context, Effect, Layer } from 'effect';
import { Ipc, invokeCommand, type Platform, PlatformSchema } from '@/core/ipc';
import type { PlatformFailure } from '../types';

type PlatformServiceShape = {
  readonly get: Effect.Effect<Platform, PlatformFailure>;
};

export class PlatformService extends Context.Service<PlatformService, PlatformServiceShape>()(
  'core/platform/PlatformService',
) {
  static readonly layer = Layer.effect(
    PlatformService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return { get: invokeCommand(ipc, 'get_platform', PlatformSchema) };
    }),
  );
}
