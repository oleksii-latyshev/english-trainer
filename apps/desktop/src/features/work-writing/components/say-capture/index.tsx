import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { Mic, Square } from 'lucide-react';
import { useContext } from 'react';
import { Button } from '@/shared/ui/button';
import { Notice } from '@/shared/ui/notice';
import { RecordButton } from '@/shared/ui/record-button';
import {
  cancelSpoken,
  retrySpokenTranscription,
  spokenViewAtom,
  startSpoken,
  stopSpoken,
} from '../../model/spoken';
import type { SpokenTarget, SpokenView } from '../../types';

type Props = { target: SpokenTarget; blockedReason: string | null };

const PROGRESS: Partial<Record<SpokenView['tag'], string>> = {
  requesting: 'Waiting for the microphone…',
  transcribing: 'Transcribing locally…',
  saving: 'Comparing with the message…',
};

function Hint({ view, blockedReason }: { view: SpokenView; blockedReason: string | null }) {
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
    <span className="text-caption text-faint">
      {blockedReason ?? 'Press and say it from memory'}
    </span>
  );
}

export function SayCapture({ target, blockedReason }: Props) {
  const registry = useContext(RegistryContext);
  const view = useAtomValue(spokenViewAtom);
  const isRecording = view.tag === 'requesting' || view.tag === 'recording';
  const isWorking = isRecording || view.tag === 'transcribing' || view.tag === 'saving';
  return (
    <div className="flex flex-col items-center gap-3">
      <div className="flex items-center gap-3">
        {isRecording ? (
          <RecordButton
            aria-label="Stop recording"
            disabled={view.tag === 'requesting'}
            onClick={() => stopSpoken(registry)}
            size="hero"
            state="live"
          >
            <Square aria-hidden="true" fill="currentColor" />
          </RecordButton>
        ) : (
          <RecordButton
            aria-label="Record"
            disabled={blockedReason !== null || isWorking}
            onClick={() => startSpoken(registry, target)}
            size="hero"
            state={isWorking ? 'busy' : 'invite'}
          >
            <Mic aria-hidden="true" />
          </RecordButton>
        )}
        {(isWorking || view.tag === 'failed') && view.tag !== 'saving' && (
          <Button onClick={() => cancelSpoken(registry)} tone="quiet">
            Cancel
          </Button>
        )}
        {view.tag === 'failed' && view.canRetryTranscription && (
          <Button onClick={() => retrySpokenTranscription(registry)} tone="secondary">
            Retry transcription
          </Button>
        )}
      </div>
      <Hint blockedReason={blockedReason} view={view} />
    </div>
  );
}
