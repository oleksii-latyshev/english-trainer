import { Effect, Option } from 'effect';
import { Atom } from 'effect/reactivity';
import type { VoiceModelProgress } from '@/core/ipc';
import { VoiceModel } from '../services/voice-model-service';
import { naturalAvailabilityAtom } from './atoms';
import { runtime } from './runtime';

const VOICE_MODEL = ['voice-model'];

export const voiceModelOfferAtom = runtime
  .atom(
    Effect.gen(function* () {
      const model = yield* VoiceModel;
      return yield* model.offer;
    }),
  )
  .pipe(Atom.runtime.withReactivity(VOICE_MODEL));

export const voiceModelProgressAtom = Atom.make<Option.Option<VoiceModelProgress>>(
  Option.none(),
).pipe(Atom.keepAlive);

export const downloadVoiceModelAtom = runtime
  .fn(
    Effect.fn('downloadVoiceModel')(function* (_: undefined, get: Atom.FnContext) {
      const model = yield* VoiceModel;
      get.set(voiceModelProgressAtom, Option.none());
      yield* model
        .download((progress) => get.set(voiceModelProgressAtom, Option.some(progress)))
        .pipe(
          Effect.asVoid,
          Effect.tap(() => Effect.sync(() => get.refresh(naturalAvailabilityAtom))),
          Effect.catch((failure) =>
            failure._tag === 'IpcError' && failure.code === 'cancelled'
              ? Effect.void
              : Effect.fail(failure),
          ),
          Effect.ensuring(Effect.sync(() => get.set(voiceModelProgressAtom, Option.none()))),
        );
    }),
    { reactivityKeys: VOICE_MODEL },
  )
  .pipe(Atom.keepAlive);

export const cancelVoiceModelDownloadAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('cancelVoiceModelDownload')(function* (_: undefined) {
      const model = yield* VoiceModel;
      yield* model.cancelDownload;
    }),
  ),
);
