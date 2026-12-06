import type {
  IpcDecodeError,
  IpcError,
  PhraseDrillAnsweredSchema,
  PhraseDrillViewSchema,
} from '@/core/ipc';

export type PhraseDrillFailure = IpcError | IpcDecodeError;

export type PhraseDrillView = typeof PhraseDrillViewSchema.Type;

export type PhraseDrillItem = PhraseDrillView['items'][number];

export type PhraseDrillAnswered = typeof PhraseDrillAnsweredSchema.Type;

export type DrillStep = NonNullable<PhraseDrillView['next']>['step'];

export type DrillNext = NonNullable<PhraseDrillView['next']>;

export type DrillAnswer = {
  readonly sessionId: number;
  readonly item: number;
  readonly step: DrillStep;
  readonly tryNumber: number;
  readonly answer: string;
};
