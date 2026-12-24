import type { IpcDecodeError, IpcError } from '@/core/ipc';

export type PermissionsFailure = IpcError | IpcDecodeError;
