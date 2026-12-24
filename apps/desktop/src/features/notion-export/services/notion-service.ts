import { Context, Effect, Layer } from 'effect';
import {
  Ipc,
  invokeCommand,
  invokeUnitCommand,
  type NotionStatus,
  NotionStatusSchema,
} from '@/core/ipc';
import type { NotionFailure } from '../types';

type NotionServiceShape = {
  readonly status: Effect.Effect<NotionStatus, NotionFailure>;
  readonly connect: (token: string) => Effect.Effect<void, NotionFailure>;
  readonly disconnect: Effect.Effect<void, NotionFailure>;
  readonly syncNow: Effect.Effect<void, NotionFailure>;
};

export class NotionService extends Context.Service<NotionService, NotionServiceShape>()(
  'features/notion-export/NotionService',
) {
  static readonly layer = Layer.effect(
    NotionService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return {
        status: invokeCommand(ipc, 'get_notion_status', NotionStatusSchema),
        connect: (token) => invokeUnitCommand(ipc, 'connect_notion', { token }),
        disconnect: invokeUnitCommand(ipc, 'disconnect_notion'),
        syncNow: invokeUnitCommand(ipc, 'sync_notion_now'),
      };
    }),
  );
}
