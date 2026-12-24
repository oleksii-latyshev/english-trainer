import type {
  IpcDecodeError,
  IpcError,
  SayBetterOverviewSchema,
  SayBetterResultSchema,
  SayBetterRunSchema,
} from '@/core/ipc';

export type SayBetterFailure = IpcError | IpcDecodeError;

export type SayBetterOverview = typeof SayBetterOverviewSchema.Type;

export type SayBetterRun = typeof SayBetterRunSchema.Type;

export type SayBetterCard = SayBetterRun['cards'][number];

export type SayBetterResult = typeof SayBetterResultSchema.Type;

export type AnswerTarget = {
  readonly sessionId: number;
  readonly sequence: number;
};
