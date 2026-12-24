import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { Mic, Square } from 'lucide-react';
import { useContext } from 'react';
import type { CaptureView } from '@/core/answer-capture';
import { Button } from '@/shared/ui/button';
import { Notice } from '@/shared/ui/notice';
import { RecordButton } from '@/shared/ui/record-button';
import {
  cancelShadow,
  retryShadowTranscription,
  shadowViewAtom,
  startShadow,
  stopShadow,
} from '../../model/shadow';

type Props = { index: number; blockedReason: string | null };

const PROGRESS: Partial<Record<CaptureView['tag'], string>> = {
  requesting: 'Waiting for the microphone…',
  transcribing: 'Transcribing locally…',
  saving: 'Comparing with Eva…',
};

function Hint({ view, blockedReason }: { view: CaptureView; blockedReason: string | null }) {
  if (view.tag === 'failed') {
    return (
      <Notice className="rounded-control max-w-xl border" role="alert" tone="warn">
        {view.message}
      </Notice>
    );
  }
  if (view.tag === 'recording') {
    return (
      <span className="text-muted min-h-6" role="status">
        {view.liveText || 'Listening… press again to stop'}
      </span>
    );
  }
  const progress = PROGRESS[view.tag];
  if (progress) {
    return (
      <span className="text-muted" role="status">
        {progress}
      </span>
    );
  }
  return (
    <span className="text-caption text-faint">{blockedReason ?? 'Say it the way Eva does'}</span>
  );
}

export function ShadowCapture({ index, blockedReason }: Props) {
  const registry = useContext(RegistryContext);
  const view = useAtomValue(shadowViewAtom);
  const isRecording = view.tag === 'requesting' || view.tag === 'recording';
  const isWorking = isRecording || view.tag === 'transcribing' || view.tag === 'saving';
  return (
    <div className="flex flex-col items-center gap-3">
      <div className="flex items-center gap-3">
        {isRecording ? (
          <RecordButton
            aria-label="Stop recording"
            disabled={view.tag === 'requesting'}
            onClick={() => stopShadow(registry)}
            size="hero"
            state="live"
          >
            <Square aria-hidden="true" fill="currentColor" />
          </RecordButton>
        ) : (
          <RecordButton
            aria-label="Say it"
            disabled={blockedReason !== null || isWorking}
            onClick={() => startShadow(registry, index)}
            size="hero"
            state={isWorking ? 'busy' : 'invite'}
          >
            <Mic aria-hidden="true" />
          </RecordButton>
        )}
        {(isWorking || view.tag === 'failed') && view.tag !== 'saving' && (
          <Button onClick={() => cancelShadow(registry)} tone="quiet">
            Cancel
          </Button>
        )}
        {view.tag === 'failed' && view.canRetryTranscription && (
          <Button onClick={() => retryShadowTranscription(registry)} tone="secondary">
            Retry transcription
          </Button>
        )}
      </div>
      <Hint blockedReason={blockedReason} view={view} />
    </div>
  );
}
