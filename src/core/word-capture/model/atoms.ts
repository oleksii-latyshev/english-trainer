import { Effect } from 'effect';
import { Atom } from 'effect/reactivity';
import { WordCaptureService } from '../services/word-capture-service';
import type { WordCaptureSettings } from '../types';
import { runtime } from './runtime';

const WORD_CAPTURE = ['word-capture'];

export const wordCaptureOverviewAtom = runtime
  .atom(Effect.flatMap(WordCaptureService, (service) => service.overview))
  .pipe(Atom.runtime.withReactivity(WORD_CAPTURE));

export const saveWordCaptureSettingsAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('saveWordCaptureSettings')(function* (settings: WordCaptureSettings) {
      const service = yield* WordCaptureService;
      return yield* service.saveSettings(settings);
    }),
    { reactivityKeys: WORD_CAPTURE },
  ),
);

export const requestWordCaptureAccessAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('requestWordCaptureAccess')(function* () {
      const service = yield* WordCaptureService;
      yield* service.requestAccess;
    }),
  ),
);
