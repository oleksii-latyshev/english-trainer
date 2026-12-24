import type { DailyLessonViewSchema, IpcDecodeError, IpcError } from '@/core/ipc';

export type LessonView = typeof DailyLessonViewSchema.Type;

export type LessonLength = LessonView['length'];

export type LessonStepId = LessonView['current'];

export type LessonStepStatus = LessonView['steps'][number]['status'];

export type LessonFailure = IpcError | IpcDecodeError;

export type StepEvidence = {
  readonly step: LessonStepId;
  readonly sessionId?: number;
  readonly wordsPerMinute?: number;
};

export type RetellHandoff = {
  readonly prompt: string;
  readonly sourceLine: string;
  readonly goalLine: string;
  readonly roundSeconds: readonly number[];
  readonly paceLine: string;
};

export type PlanPhrase = {
  readonly phrase: string;
  readonly meaning: string;
  readonly example: string | null;
};
