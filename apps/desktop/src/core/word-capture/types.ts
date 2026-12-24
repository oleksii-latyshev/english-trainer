import type {
  IpcDecodeError,
  IpcError,
  SavedWordSchema,
  WordCaptureOverviewSchema,
  WordCaptureSchema,
  WordCaptureSettingsSchema,
} from '@/core/ipc';

export type WordCaptureOverview = typeof WordCaptureOverviewSchema.Type;

export type WordCaptureSettings = typeof WordCaptureSettingsSchema.Type;

export type WordCapture = typeof WordCaptureSchema.Type;

export type SavedWord = typeof SavedWordSchema.Type;

export type WordCaptureFailure = IpcError | IpcDecodeError;
