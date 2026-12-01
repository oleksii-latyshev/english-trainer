import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { Mic, Square } from 'lucide-react';
import { useContext } from 'react';
import { Button } from '@/shared/ui/button';
import { Notice } from '@/shared/ui/notice';
import { RecordButton } from '@/shared/ui/record-button';
import type { RehearsePass } from '../../helpers/rehearse-blanks';
import {
  cancelRehearseSpoken,
  rehearseSpokenViewAtom,
  retryRehearseTranscription,
  spokenViewKey,
  startRehearseSpoken,
  stopRehearseSpoken,
} from '../../model/rehearse';
import type { SpokenView } from '../../types';

type Props = {
  sessionId: number;
  sequence: number;
  pass: RehearsePass;
  blockedReason: string | null;
};

const PROGRESS: Partial<Record<SpokenView['tag'], string>> = {
  requesting: 'Waiting for the microphone…',
  transcribing: 'Transcribing locally…',
  saving: 'Comparing your answer…',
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
        {view.liveText || 'Recording. Say your answer, then stop.'}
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
      {blockedReason ?? 'Press the microphone, say it, then press it again to stop.'}
    </span>
  );
}

export function RehearseCapture({ sessionId, sequence, pass, blockedReason }: Props) {
  const registry = useContext(RegistryContext);
  const target = { sessionId, sequence, pass };
  const view = useAtomValue(rehearseSpokenViewAtom(spokenViewKey(target)));
  const isRecording = view.tag === 'requesting' || view.tag === 'recording';
  const isWorking = isRecording || view.tag === 'transcribing' || view.tag === 'saving';
  return (
    <div className="flex flex-col items-center gap-3">
      <div className="flex items-center gap-3">
        {isRecording ? (
          <RecordButton
            aria-label="Stop recording"
            disabled={view.tag === 'requesting'}
            onClick={() => stopRehearseSpoken(registry)}
            state="live"
          >
            <Square aria-hidden="true" fill="currentColor" />
          </RecordButton>
        ) : (
          <RecordButton
            aria-label="Record answer"
            disabled={blockedReason !== null || view.tag === 'busy' || isWorking}
            onClick={() => startRehearseSpoken(registry, target)}
            state={isWorking ? 'busy' : 'ready'}
          >
            <Mic aria-hidden="true" />
          </RecordButton>
        )}
        {(isWorking || view.tag === 'failed') && view.tag !== 'saving' && (
          <Button onClick={() => cancelRehearseSpoken(registry)} tone="quiet">
            Cancel
          </Button>
        )}
        {view.tag === 'failed' && view.canRetryTranscription && (
          <Button onClick={() => retryRehearseTranscription(registry)} tone="secondary">
            Retry transcription
          </Button>
        )}
      </div>
      <Hint blockedReason={blockedReason} view={view} />
    </div>
  );
}
