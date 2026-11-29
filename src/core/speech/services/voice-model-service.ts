import { Context, Effect, Layer } from 'effect';
import {
  Ipc,
  type IpcDecodeError,
  type IpcError,
  invokeCommand,
  invokeUnitCommand,
  openChannel,
  type VoiceModelOffer,
  VoiceModelOfferSchema,
  type VoiceModelProgress,
  VoiceModelProgressSchema,
} from '@/core/ipc';

type Call<A> = Effect.Effect<A, IpcError | IpcDecodeError>;

export type VoiceModelShape = {
  readonly offer: Call<VoiceModelOffer>;
  readonly download: (onProgress: (progress: VoiceModelProgress) => void) => Call<VoiceModelOffer>;
  readonly cancelDownload: Call<void>;
};

export class VoiceModel extends Context.Service<VoiceModel, VoiceModelShape>()(
  'core/speech/VoiceModel',
) {
  static readonly layer = Layer.effect(
    VoiceModel,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return {
        offer: Effect.suspend(() =>
          invokeCommand(ipc, 'get_voice_model_offer', VoiceModelOfferSchema),
        ),
        download: (onProgress) =>
          Effect.suspend(() =>
            invokeCommand(ipc, 'download_voice_model', VoiceModelOfferSchema, {
              on_progress: openChannel(VoiceModelProgressSchema, onProgress),
            }),
          ),
        cancelDownload: Effect.suspend(() => invokeUnitCommand(ipc, 'cancel_voice_model_download')),
      };
    }),
  );
}
