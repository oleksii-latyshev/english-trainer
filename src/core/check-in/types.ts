import type {
  CheckInOverviewSchema,
  CheckInSettingsSchema,
  ConstructionAttemptSchema,
  IpcDecodeError,
  IpcError,
} from '@/core/ipc';

export type CheckInOverview = typeof CheckInOverviewSchema.Type;

export type CheckInSettings = typeof CheckInSettingsSchema.Type;

export type ConstructionCard = CheckInOverview['construction'];

export type ConstructionAttempt = typeof ConstructionAttemptSchema.Type;

export type CheckInFailure = IpcError | IpcDecodeError;

export type OpenRequest = { readonly path: string; readonly id: number };
