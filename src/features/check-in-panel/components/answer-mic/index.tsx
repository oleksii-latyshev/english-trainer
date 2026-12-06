import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { Mic, Square } from 'lucide-react';
import { useContext } from 'react';
import type { CaptureView } from '@/core/answer-capture';
import { Button } from '@/shared/ui/button';
import { Notice } from '@/shared/ui/notice';
import { RecordButton } from '@/shared/ui/record-button';
import { answerViewAtom, retryTranscription, toggleAnswer } from '../../model/answer';

type Props = {
  hint: string;
  untilStopped: boolean;
  isDisabled?: boolean;
};

function statusOf(view: CaptureView, hint: string) {
  switch (view.tag) {
    case 'idle':
      return hint;
    case 'requesting':
      return 'Opening the microphone…';
    case 'recording':
      return view.liveText === '' ? 'Listening…' : view.liveText;
    case 'transcribing':
      return 'Transcribing…';
    case 'saving':
      return 'Checking…';
    case 'failed':
      return view.message;
  }
}

export function AnswerMic({ hint, untilStopped, isDisabled = false }: Props) {
  const registry = useContext(RegistryContext);
  const view = useAtomValue(answerViewAtom);
  const isRecording = view.tag === 'recording';
  const isBusy = view.tag === 'requesting' || view.tag === 'transcribing' || view.tag === 'saving';
  return (
    <div className="flex flex-col items-center gap-2 py-1">
      <RecordButton
        aria-label={isRecording ? 'Stop and send' : 'Start speaking'}
        disabled={!isRecording && (isDisabled || isBusy)}
        onClick={() => toggleAnswer(registry, untilStopped)}
        size="hero"
        state={isRecording ? 'live' : 'ready'}
      >
        {isRecording ? (
          <Square aria-hidden="true" fill="currentColor" />
        ) : (
          <Mic aria-hidden="true" />
        )}
      </RecordButton>
      <p
        aria-live="polite"
        className="text-muted m-0 max-w-full text-center text-xs wrap-break-word"
      >
        {statusOf(view, hint)}
      </p>
      {view.tag === 'failed' && view.canRetryTranscription && (
        <Button onClick={() => retryTranscription(registry)} size="sm" tone="secondary">
          Transcribe again
        </Button>
      )}
      {view.tag === 'failed' && !view.canRetryTranscription && (
        <Notice role="alert" tone="warn">
          Press the microphone to try again.
        </Notice>
      )}
    </div>
  );
}
