import { RegistryContext, useAtomMount, useAtomValue } from '@effect/atom-react';
import { Mic, Square, Volume2 } from 'lucide-react';
import { useContext, useEffect } from 'react';
import { BUSY_CAPTURE_REASON, liveTranscriptAtom } from '@/core/answer-capture';
import { createPlayback } from '@/core/speech';
import { Button } from '@/shared/ui/button';
import { LiveTranscript } from '@/shared/ui/live-transcript';
import { Notice } from '@/shared/ui/notice';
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
  question: string;
  blockedReason: string | null;
  isSaving: boolean;
  recordLabel?: string;
};

const PROGRESS: Partial<Record<SpokenView['tag'], string>> = {
  requesting: 'Waiting for the microphone…',
  transcribing: 'Transcribing locally…',
  saving: 'Saving your answer…',
};

function Status({ view }: { view: SpokenView }) {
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
        Recording. Answer aloud, then stop.
      </span>
    ) : null;
  }
  const progress = PROGRESS[view.tag];
  return progress ? (
    <span className="text-muted" role="status">
      {progress}
    </span>
  ) : null;
}

export function SpokenAnswer({
  target,
  question,
  blockedReason,
  isSaving,
  recordLabel = 'Record answer',
}: Props) {
  const registry = useContext(RegistryContext);
  const view = useAtomValue(spokenViewAtom(target.key));
  const liveText = useAtomValue(liveTranscriptAtom);
  useAtomMount(spokenKeyboardAtom);
  useEffect(() => () => releaseSpoken(registry, target.key), [registry, target.key]);
  const isRecording = view.tag === 'requesting' || view.tag === 'recording';
  const isWorking = isRecording || view.tag === 'transcribing' || view.tag === 'saving';
  const reason = blockedReason ?? (view.tag === 'busy' ? BUSY_CAPTURE_REASON : null);

  return (
    <div className="flex flex-col items-center gap-4">
      <div className="flex flex-wrap items-center justify-center gap-2">
        <Button onClick={() => createPlayback(registry).play(question)} tone="secondary">
          <Volume2 aria-hidden="true" />
          Hear the question
        </Button>
        {isRecording ? (
          <Button
            disabled={view.tag === 'requesting'}
            onClick={() => stopSpoken(registry)}
            tone="primary"
          >
            <Square aria-hidden="true" fill="currentColor" />
            Stop recording
          </Button>
        ) : (
          <Button
            disabled={blockedReason !== null || view.tag === 'busy' || isWorking || isSaving}
            onClick={() => startSpoken(registry, target)}
            tone="primary"
          >
            <Mic aria-hidden="true" />
            {recordLabel}
          </Button>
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
      <Status view={view} />
      {reason && <p className="text-faint m-0 text-xs">{reason}</p>}
    </div>
  );
}
