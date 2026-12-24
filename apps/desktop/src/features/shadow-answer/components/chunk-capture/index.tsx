import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { Mic, Square } from 'lucide-react';
import { useContext } from 'react';
import { BUSY_CAPTURE_REASON } from '@/core/answer-capture';
import { Button } from '@/shared/ui/button';
import { Notice } from '@/shared/ui/notice';
import { RecordButton } from '@/shared/ui/record-button';
import {
  cancelChunk,
  chunkCaptureViewAtom,
  retryChunkTranscription,
  sayChunk,
  stopChunk,
} from '../../model/shadow';
import type { ChunkCaptureView } from '../../types';

type Props = { onSkip: () => void };

const PROGRESS: Partial<Record<ChunkCaptureView['tag'], string>> = {
  requesting: 'Waiting for the microphone…',
  transcribing: 'Transcribing locally…',
  saving: 'Checking the words…',
  busy: BUSY_CAPTURE_REASON,
};

function Hint({ view }: { view: ChunkCaptureView }) {
  if (view.tag === 'failed') {
    return (
      <Notice className="rounded-control border" role="alert" tone="warn">
        {view.message}
      </Notice>
    );
  }
  if (view.tag === 'recording') {
    return (
      <span className="text-caption text-muted" role="status">
        {view.liveText || 'Listening… press again to stop'}
      </span>
    );
  }
  const progress = PROGRESS[view.tag];
  if (progress) {
    return (
      <span className="text-caption text-muted" role="status">
        {progress}
      </span>
    );
  }
  return <span className="text-caption text-faint">Listen, then say it the same way</span>;
}

export function ChunkCapture({ onSkip }: Props) {
  const registry = useContext(RegistryContext);
  const view = useAtomValue(chunkCaptureViewAtom);
  const isRecording = view.tag === 'requesting' || view.tag === 'recording';
  const isWorking = isRecording || view.tag === 'transcribing' || view.tag === 'saving';
  return (
    <div className="flex flex-col gap-2">
      <div className="flex flex-wrap items-center gap-2">
        {isRecording ? (
          <RecordButton
            aria-label="Stop recording"
            disabled={view.tag === 'requesting'}
            onClick={() => stopChunk(registry)}
            state="live"
          >
            <Square aria-hidden="true" fill="currentColor" />
          </RecordButton>
        ) : (
          <RecordButton
            aria-label="Say this chunk"
            disabled={isWorking || view.tag === 'busy'}
            onClick={() => sayChunk(registry)}
            state={isWorking ? 'busy' : 'invite'}
          >
            <Mic aria-hidden="true" />
          </RecordButton>
        )}
        {(isWorking || view.tag === 'failed') && view.tag !== 'saving' && (
          <Button onClick={() => cancelChunk(registry)} size="sm" tone="quiet">
            Cancel
          </Button>
        )}
        {view.tag === 'failed' && view.canRetryTranscription && (
          <Button onClick={() => retryChunkTranscription(registry)} size="sm" tone="secondary">
            Retry transcription
          </Button>
        )}
        {!isWorking && (
          <Button onClick={onSkip} size="sm" tone="quiet">
            Skip
          </Button>
        )}
      </div>
      <Hint view={view} />
    </div>
  );
}
