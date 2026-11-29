import type { IpcDecodeError, IpcError } from '@/core/ipc';

export type PlatformFailure = IpcError | IpcDecodeError;
