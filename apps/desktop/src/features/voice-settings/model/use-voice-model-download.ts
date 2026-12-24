import { useAtomSet, useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { ipcFailureMessage } from '@/core/ipc';
import {
  cancelVoiceModelDownloadAtom,
  downloadVoiceModelAtom,
  voiceModelOfferAtom,
  voiceModelProgressAtom,
} from '@/core/speech';
import { VOICE_DOWNLOAD_FAILED } from '../helpers/voice-model-copy';

export function useVoiceModelDownload() {
  const offer = Option.getOrUndefined(AsyncResult.value(useAtomValue(voiceModelOfferAtom)));
  const result = useAtomValue(downloadVoiceModelAtom);
  const progress = Option.getOrUndefined(useAtomValue(voiceModelProgressAtom));
  const download = useAtomSet(downloadVoiceModelAtom);
  const cancel = useAtomSet(cancelVoiceModelDownloadAtom);
  const isDownloading = AsyncResult.isWaiting(result);
  const failure = isDownloading
    ? undefined
    : Option.getOrUndefined(
        Option.map(AsyncResult.error(result), (error) =>
          ipcFailureMessage(error, VOICE_DOWNLOAD_FAILED),
        ),
      );
  return {
    offer,
    progress,
    isDownloading,
    failure,
    isNotInstalled: offer?.is_installed === false,
    hasJustInstalled: AsyncResult.isSuccess(result) && offer?.is_installed === true,
    start: () => download(undefined),
    cancel: () => cancel(undefined),
  };
}
