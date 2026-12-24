import type { IpcDecodeError, IpcError, ProgressSchema } from '@/core/ipc';

export type ProgressSnapshot = typeof ProgressSchema.Type;

export type ProgressFailure = IpcError | IpcDecodeError;

export type CrutchProgress = ProgressSnapshot['crutches'][number];

export type ConnectorProgress = ProgressSnapshot['connectors'][number];
