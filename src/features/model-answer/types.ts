import type { IpcDecodeError, IpcError, ModelAnswerViewSchema, ShadowTakeSchema } from '@/core/ipc';

export type ModelAnswer = typeof ModelAnswerViewSchema.Type;

export type ShadowResult = typeof ShadowTakeSchema.Type;

export type ModelAnswerFailure = IpcError | IpcDecodeError;

export type AnswerTopic = {
  readonly topicId: string;
  readonly topicCustom: string | null;
};
