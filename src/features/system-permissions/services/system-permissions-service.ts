import { Context, Effect, Layer, Schema } from 'effect';
import { Ipc, invokeCommand, type SystemPermissions, SystemPermissionsSchema } from '@/core/ipc';
import type { PermissionsFailure } from '../types';

type SystemPermissionsServiceShape = {
  readonly read: Effect.Effect<SystemPermissions | null, PermissionsFailure>;
};

export class SystemPermissionsService extends Context.Service<
  SystemPermissionsService,
  SystemPermissionsServiceShape
>()('features/system-permissions/SystemPermissionsService') {
  static readonly layer = Layer.effect(
    SystemPermissionsService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return {
        read: invokeCommand(ipc, 'get_system_permissions', Schema.NullOr(SystemPermissionsSchema)),
      };
    }),
  );
}
