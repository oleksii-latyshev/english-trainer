import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { Mic, Square } from 'lucide-react';
import { type ReactNode, useContext } from 'react';
import type { CaptureView } from '@/core/answer-capture';
import { Button } from '@/shared/ui/button';
import { answerViewAtom, retryTranscription, toggleAnswer } from '../../model/answer';
import { CardActions } from './actions';
import { LiveAnswer } from './live-answer';
import { CardAlert, CardNote } from './note';

type Props = {
  startLabel: string;
  stopLabel: string;
  hint?: string;
  target?: string;
  untilStopped: boolean;
  isDisabled?: boolean;
  secondary?: ReactNode;
};

function statusOf(view: CaptureView, hint: string | undefined): string | null {
  switch (view.tag) {
    case 'idle':
      return hint ?? null;
    case 'requesting':
      return 'Opening the microphone…';
    case 'transcribing':
      return 'Transcribing…';
    case 'saving':
      return 'Checking…';
    case 'recording':
    case 'failed':
      return null;
  }
}

export function AnswerControls({
  startLabel,
  stopLabel,
  hint,
  target,
  untilStopped,
  isDisabled = false,
  secondary,
}: Props) {
  const registry = useContext(RegistryContext);
  const view = useAtomValue(answerViewAtom);
  const isRecording = view.tag === 'recording';
  const isBusy = view.tag === 'requesting' || view.tag === 'transcribing' || view.tag === 'saving';
  const status = statusOf(view, hint);
  return (
    <>
      {view.tag === 'recording' && <LiveAnswer target={target} text={view.liveText} />}
      {status !== null && <CardNote>{status}</CardNote>}
      {view.tag === 'failed' && <CardAlert>{view.message}</CardAlert>}
      <CardActions>
        <Button
          className="flex-1"
          disabled={!isRecording && (isDisabled || isBusy)}
          onClick={() => toggleAnswer(registry, untilStopped)}
          tone="primary"
        >
          {isRecording ? (
            <Square aria-hidden="true" fill="currentColor" />
          ) : (
            <Mic aria-hidden="true" />
          )}
          {isRecording ? stopLabel : startLabel}
        </Button>
        {!isRecording && secondary}
      </CardActions>
      {view.tag === 'failed' && view.canRetryTranscription && (
        <Button onClick={() => retryTranscription(registry)} size="sm" tone="secondary">
          Transcribe again
        </Button>
      )}
    </>
  );
}
