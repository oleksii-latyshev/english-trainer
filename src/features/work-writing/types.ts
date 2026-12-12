import type { CaptureView } from '@/core/answer-capture';
import type {
  IpcDecodeError,
  IpcError,
  SpokenPartCheckSchema,
  WorkFeedbackSchema,
  WorkKind,
  WorkSituationSchema,
} from '@/core/ipc';

export type WorkFailure = IpcError | IpcDecodeError;

export type WorkSituationView = typeof WorkSituationSchema.Type;

export type WorkFeedbackView = typeof WorkFeedbackSchema.Type;

export type SpokenPartView = typeof SpokenPartCheckSchema.Type;

export type SayStep =
  | { readonly tag: 'read' }
  | { readonly tag: 'hidden'; readonly isPeeking: boolean }
  | { readonly tag: 'checked'; readonly heard: string; readonly check: SpokenPartView };

export type RunStage =
  | { readonly tag: 'pick' }
  | { readonly tag: 'loading'; readonly kind: WorkKind; readonly offset: number }
  | {
      readonly tag: 'write';
      readonly kind: WorkKind;
      readonly offset: number;
      readonly situation: WorkSituationView;
    }
  | {
      readonly tag: 'checking';
      readonly kind: WorkKind;
      readonly offset: number;
      readonly situation: WorkSituationView;
      readonly draft: string;
    }
  | {
      readonly tag: 'feedback';
      readonly kind: WorkKind;
      readonly offset: number;
      readonly feedback: WorkFeedbackView;
    }
  | {
      readonly tag: 'say';
      readonly kind: WorkKind;
      readonly offset: number;
      readonly feedback: WorkFeedbackView;
      readonly index: number;
      readonly step: SayStep;
      readonly results: readonly SpokenPartView[];
    }
  | {
      readonly tag: 'done';
      readonly kind: WorkKind;
      readonly offset: number;
      readonly feedback: WorkFeedbackView;
      readonly results: readonly SpokenPartView[];
    };

export type SpokenTarget = { readonly index: number; readonly part: string };

export type SpokenView = CaptureView;

export type DayPhrase = { readonly phrase: string; readonly forms: readonly string[] };
