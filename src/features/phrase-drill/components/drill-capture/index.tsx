import { RegistryContext, useAtomMount, useAtomValue } from '@effect/atom-react';
import { Mic, Square } from 'lucide-react';
import { useContext, useEffect } from 'react';
import { liveTranscriptAtom } from '@/core/answer-capture';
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
};

const PROGRESS: Partial<Record<SpokenView['tag'], string>> = {
  requesting: 'Waiting for the microphone…',
  transcribing: 'Transcribing locally…',
  saving: 'Checking your answer…',
};

const BUSY_REASON = 'Finish or cancel the other answer first.';

function Hint({ view, blockedReason }: { view: SpokenView; blockedReason: string | null }) {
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
      {blockedReason ?? (view.tag === 'busy' ? BUSY_REASON : 'Press and answer aloud')}
    </span>
  );
}

export function DrillCapture({ target, blockedReason }: Props) {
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
      <Hint blockedReason={blockedReason} view={view} />
    </div>
  );
}
