import type {
  IpcDecodeError,
  IpcError,
  RehearsalResultSchema,
  RehearsalRunSchema,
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

export type RehearsalRun = typeof RehearsalRunSchema.Type;

export type RehearsalCard = RehearsalRun['cards'][number];

export type RehearsalResult = typeof RehearsalResultSchema.Type;

export type RehearsalAnswer = {
  readonly sessionId: number;
  readonly sequence: number;
  readonly pass: number;
  readonly transcript: string;
  readonly peeked: boolean;
};
