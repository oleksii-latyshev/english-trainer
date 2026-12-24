import { Schema } from 'effect';
import type { PermissionState } from '../bindings/PermissionState';
import type { SystemPermissions } from '../bindings/SystemPermissions';
import { bindingSchema } from './binding-schema';

const PermissionStateSchema = bindingSchema<PermissionState>()(
  Schema.Literals(['allowed', 'not_allowed', 'not_asked', 'unknown']),
);

export const SystemPermissionsSchema = bindingSchema<SystemPermissions>()(
  Schema.Struct({
    microphone: PermissionStateSchema,
    notifications: PermissionStateSchema,
    focus: PermissionStateSchema,
    accessibility: PermissionStateSchema,
  }),
);
