import { Context, Effect, Layer, Stream } from 'effect';
import {
  Ipc,
  IpcEvents,
  invokeCommand,
  PHRASE_DRILLS_UPDATED_EVENT,
  PhraseDrillAnsweredSchema,
  PhraseDrillsUpdatedSchema,
  PhraseDrillViewSchema,
} from '@/core/ipc';
import type {
  DrillAnswer,
  PhraseDrillAnswered,
  PhraseDrillFailure,
  PhraseDrillView,
} from '../types';

type PhraseDrillServiceShape = {
  readonly start: (sessionId: number | null) => Effect.Effect<PhraseDrillView, PhraseDrillFailure>;
  readonly answer: (answer: DrillAnswer) => Effect.Effect<PhraseDrillAnswered, PhraseDrillFailure>;
  readonly retry: (sessionId: number) => Effect.Effect<PhraseDrillView, PhraseDrillFailure>;
  readonly updates: Stream.Stream<void>;
};

export class PhraseDrillService extends Context.Service<
  PhraseDrillService,
  PhraseDrillServiceShape
>()('core/phrase-drill/PhraseDrillService') {
  static readonly layer = Layer.effect(
    PhraseDrillService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      const events = yield* IpcEvents;
      return {
        start: (sessionId) =>
          invokeCommand(ipc, 'start_phrase_drill', PhraseDrillViewSchema, { sessionId }),
        answer: (answer) =>
          invokeCommand(ipc, 'answer_phrase_drill', PhraseDrillAnsweredSchema, { ...answer }),
        retry: (sessionId) =>
          invokeCommand(ipc, 'retry_phrase_drill', PhraseDrillViewSchema, { sessionId }),
        updates: events
          .listen(PHRASE_DRILLS_UPDATED_EVENT, PhraseDrillsUpdatedSchema)
          .pipe(Stream.map(() => undefined)),
      };
    }),
  );
}
