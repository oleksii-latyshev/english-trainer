import { RegistryContext, useAtomMount, useAtomValue } from '@effect/atom-react';
import { Mic, Square } from 'lucide-react';
import { useContext, useEffect } from 'react';
import { BUSY_CAPTURE_REASON, liveTranscriptAtom } from '@/core/answer-capture';
import { Button } from '@/shared/ui/button';
import { LiveTranscript } from '@/shared/ui/live-transcript';
import { Notice } from '@/shared/ui/notice';
import { RecordButton } from '@/shared/ui/record-button';
import {
  cancelSpoken,
  releaseSpoken,
  retrySpokenTranscription,
  spokenKeyboardAtom,
  spokenViewAtom,
  startSpoken,
  stopSpoken,
} from '../../model/spoken';
import type { SpokenTarget, SpokenView } from '../../types';

type Props = {
  target: SpokenTarget;
  blockedReason: string | null;
  idleHint?: string;
};

const PROGRESS: Partial<Record<SpokenView['tag'], string>> = {
  requesting: 'Waiting for the microphone…',
  transcribing: 'Transcribing locally…',
  saving: 'Checking your answer…',
};

type HintProps = { view: SpokenView; blockedReason: string | null; idleHint: string };

function Hint({ view, blockedReason, idleHint }: HintProps) {
  if (view.tag === 'failed') {
    return (
      <Notice className="rounded-control max-w-xl border" role="alert" tone="warn">
        {view.message}
      </Notice>
    );
  }
  if (view.tag === 'recording') {
    return view.liveText === '' ? (
      <span className="text-muted min-h-6" role="status">
        Listening… press again to stop
      </span>
    ) : null;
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
    <span className="text-caption text-muted font-semibold">
      {blockedReason ?? (view.tag === 'busy' ? BUSY_CAPTURE_REASON : idleHint)}
    </span>
  );
}

export function DrillCapture({
  target,
  blockedReason,
  idleHint = 'Press and answer aloud',
}: Props) {
  const registry = useContext(RegistryContext);
  const view = useAtomValue(spokenViewAtom(target.key));
  const liveText = useAtomValue(liveTranscriptAtom);
  useAtomMount(spokenKeyboardAtom);
  useEffect(() => () => releaseSpoken(registry, target.key), [registry, target.key]);
  const isRecording = view.tag === 'requesting' || view.tag === 'recording';
  const isWorking = isRecording || view.tag === 'transcribing' || view.tag === 'saving';
  return (
    <div className="my-auto flex flex-col items-center gap-3">
      <div className="flex items-center gap-3">
        {isRecording ? (
          <RecordButton
            aria-label="Stop recording"
            disabled={view.tag === 'requesting'}
            onClick={() => stopSpoken(registry)}
            state="live"
          >
            <Square aria-hidden="true" fill="currentColor" />
          </RecordButton>
        ) : (
          <RecordButton
            aria-label="Record answer"
            disabled={blockedReason !== null || view.tag === 'busy' || isWorking}
            onClick={() => startSpoken(registry, target)}
            state={isWorking ? 'busy' : 'ready'}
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
      {isWorking && <LiveTranscript className="w-full max-w-xl" text={liveText} />}
      <Hint blockedReason={blockedReason} idleHint={idleHint} view={view} />
    </div>
  );
}
