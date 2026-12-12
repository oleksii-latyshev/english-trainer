import type {
  GapCheckSchema,
  IpcDecodeError,
  IpcError,
  ModelAnswerViewSchema,
  ShadowTakeSchema,
} from '@/core/ipc';

export type ModelAnswer = typeof ModelAnswerViewSchema.Type;

export type GapResult = typeof GapCheckSchema.Type;

export type AnswerGap = ModelAnswer['gaps'][number];

export type ShadowResult = typeof ShadowTakeSchema.Type;

export type ModelAnswerFailure = IpcError | IpcDecodeError;

export type AnswerTopic = {
  readonly topicId: string;
  readonly topicCustom: string | null;
};

export type GapOutcome = GapResult & { readonly typed: string };

export type ShadowOutcome =
  | {
      readonly tag: 'checked';
      readonly index: number;
      readonly heard: string;
      readonly take: ShadowResult;
    }
  | { readonly tag: 'failed'; readonly index: number };
