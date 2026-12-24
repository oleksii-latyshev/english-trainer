import { Context, Effect, Layer } from 'effect';
import {
  Ipc,
  invokeCommand,
  SpokenPartCheckSchema,
  WorkFeedbackSchema,
  type WorkKind,
  WorkSituationSchema,
} from '@/core/ipc';
import type { SpokenPartView, WorkFailure, WorkFeedbackView, WorkSituationView } from '../types';

type WorkWritingServiceShape = {
  readonly situation: (
    kind: WorkKind,
    offset: number,
  ) => Effect.Effect<WorkSituationView, WorkFailure>;
  readonly checkMessage: (
    situation: WorkSituationView,
    draft: string,
  ) => Effect.Effect<WorkFeedbackView, WorkFailure>;
  readonly checkSpokenPart: (
    part: string,
    transcript: string,
  ) => Effect.Effect<SpokenPartView, WorkFailure>;
};

export class WorkWritingService extends Context.Service<
  WorkWritingService,
  WorkWritingServiceShape
>()('features/work-writing/WorkWritingService') {
  static readonly layer = Layer.effect(
    WorkWritingService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return {
        situation: (kind, offset) =>
          invokeCommand(ipc, 'get_work_situation', WorkSituationSchema, { kind, offset }),
        checkMessage: (situation, draft) =>
          invokeCommand(ipc, 'check_work_message', WorkFeedbackSchema, { situation, draft }),
        checkSpokenPart: (part, transcript) =>
          invokeCommand(ipc, 'check_work_spoken_part', SpokenPartCheckSchema, {
            part,
            transcript,
          }),
      };
    }),
  );
}
