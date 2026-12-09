import { Context, Effect, Layer, Schema, type Stream } from 'effect';
import {
  Ipc,
  IpcEvents,
  invokeCommand,
  invokeUnitCommand,
  SavedWordSchema,
  WordCaptureOverviewSchema,
  WordCaptureSchema,
} from '@/core/ipc';
import type {
  SavedWord,
  WordCapture,
  WordCaptureFailure,
  WordCaptureOverview,
  WordCaptureSettings,
} from '../types';

const CAPTURE_EVENT = 'word-capture';
const MEMORY_PATH = '/memory';

type WordCaptureServiceShape = {
  readonly overview: Effect.Effect<WordCaptureOverview, WordCaptureFailure>;
  readonly saveSettings: (
    settings: WordCaptureSettings,
  ) => Effect.Effect<WordCaptureOverview, WordCaptureFailure>;
  readonly requestAccess: Effect.Effect<void, WordCaptureFailure>;
  readonly current: Effect.Effect<WordCapture | null, WordCaptureFailure>;
  readonly saveWord: (
    phrase: string,
    meaning: string,
  ) => Effect.Effect<SavedWord, WordCaptureFailure>;
  readonly hidePanel: Effect.Effect<void, WordCaptureFailure>;
  readonly openMemory: Effect.Effect<void, WordCaptureFailure>;
  readonly captures: Stream.Stream<number>;
};

export class WordCaptureService extends Context.Service<
  WordCaptureService,
  WordCaptureServiceShape
>()('core/word-capture/WordCaptureService') {
  static readonly layer = Layer.effect(
    WordCaptureService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      const events = yield* IpcEvents;
      return {
        overview: invokeCommand(ipc, 'get_word_capture_overview', WordCaptureOverviewSchema),
        saveSettings: (settings) =>
          invokeCommand(ipc, 'save_word_capture_settings', WordCaptureOverviewSchema, {
            settings,
          }),
        requestAccess: invokeUnitCommand(ipc, 'request_word_capture_access'),
        current: invokeCommand(ipc, 'current_word_capture', Schema.NullOr(WordCaptureSchema)),
        saveWord: (phrase, meaning) =>
          invokeCommand(ipc, 'save_captured_word', SavedWordSchema, { phrase, meaning }),
        hidePanel: invokeUnitCommand(ipc, 'hide_word_capture_panel'),
        openMemory: invokeUnitCommand(ipc, 'open_in_main_window', { path: MEMORY_PATH }),
        captures: events.listen(CAPTURE_EVENT, Schema.Int),
      };
    }),
  );
}
