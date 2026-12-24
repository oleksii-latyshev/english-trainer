import { Button } from '@/shared/ui/button';
import { FormRow } from '@/shared/ui/form-row';
import { Notice } from '@/shared/ui/notice';
import { ProgressBar } from '@/shared/ui/progress-bar';
import { voiceDownloadProgressText, voiceDownloadTitle } from '../../helpers/voice-model-copy';
import { useVoiceModelDownload } from '../../model/use-voice-model-download';

export function VoiceModelDownload() {
  const model = useVoiceModelDownload();
  const { offer } = model;

  if (!offer) return null;
  if (offer.is_installed && !model.hasJustInstalled && !model.isDownloading) return null;

  return (
    <>
      <FormRow
        description="Downloaded once, then used offline. Until then Eva speaks with a system voice."
        title={voiceDownloadTitle(offer.size_bytes)}
      >
        {!offer.is_installed && !model.isDownloading && (
          <Button aria-label="Download Eva's natural voice" onClick={model.start} tone="primary">
            {model.failure ? 'Try again' : 'Download'}
          </Button>
        )}
        {model.isDownloading && (
          <Button aria-label="Cancel the voice download" onClick={model.cancel} tone="secondary">
            Cancel
          </Button>
        )}
      </FormRow>
      {model.isDownloading && (
        <Notice role="status" tone="quiet">
          <ProgressBar
            className="mb-1.5"
            label="Natural voice download"
            max={model.progress?.total_bytes ?? offer.size_bytes}
            value={model.progress?.downloaded_bytes ?? 0}
          />
          <p>{voiceDownloadProgressText(model.progress)}</p>
        </Notice>
      )}
      {model.failure && (
        <Notice role="alert" tone="error">
          {model.failure}
        </Notice>
      )}
      {model.hasJustInstalled && (
        <Notice role="status" tone="quiet">
          Eva's natural voice is downloaded.
        </Notice>
      )}
    </>
  );
}
