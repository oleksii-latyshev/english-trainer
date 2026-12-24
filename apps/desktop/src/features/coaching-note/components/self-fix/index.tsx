import { RegistryContext, useAtom, useAtomValue } from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { Mic, Square } from 'lucide-react';
import { type FormEvent, useContext, useEffect } from 'react';
import type { SelfFixPrompt } from '@/core/mistakes';
import { Button } from '@/shared/ui/button';
import { HintPill } from '@/shared/ui/hint-pill';
import { MarkedSentence } from '@/shared/ui/marked-sentence';
import { Notice } from '@/shared/ui/notice';
import { Textarea } from '@/shared/ui/textarea';
import { answerKey } from '../../helpers/answer-key';
import { SELF_FIX_INSTRUCTION, SELF_FIX_TITLE } from '../../helpers/self-fix-copy';
import {
  cancelSelfFixSpeech,
  retrySelfFixTranscription,
  selfFixDraftAtom,
  selfFixHeardAtom,
  selfFixSpeechViewAtom,
  startSelfFixSpeech,
  stopSelfFixSpeech,
  submitSelfFixAtom,
} from '../../model/self-fix';
import type { AnswerTarget, SelfFixSpeechView } from '../../types';

type Props = {
  target: AnswerTarget;
  prompt: SelfFixPrompt;
};

const PROGRESS: Partial<Record<SelfFixSpeechView['tag'], string>> = {
  requesting: 'Waiting for the microphone…',
  transcribing: 'Transcribing locally…',
  saving: 'Checking your answer…',
};

function Status({ view }: { view: SelfFixSpeechView }) {
  if (view.tag === 'failed') {
    return (
      <Notice className="rounded-control border" role="alert" tone="warn">
        {view.message}
      </Notice>
    );
  }
  if (view.tag === 'recording') {
    return (
      <span className="text-caption text-muted min-h-5" role="status">
        {view.liveText || 'Recording. Say the fixed sentence, then stop.'}
      </span>
    );
  }
  const progress = PROGRESS[view.tag];
  return progress ? (
    <span className="text-caption text-muted" role="status">
      {progress}
    </span>
  ) : null;
}

export function SelfFix({ target, prompt }: Props) {
  const registry = useContext(RegistryContext);
  const key = answerKey(target);
  const [draft, setDraft] = useAtom(selfFixDraftAtom(key));
  const isHeard = useAtomValue(selfFixHeardAtom(key));
  const [submitted, submit] = useAtom(submitSelfFixAtom);
  const view = useAtomValue(selfFixSpeechViewAtom(key));
  useEffect(() => () => cancelSelfFixSpeech(registry), [registry]);
  const value = draft ?? prompt.prefill;
  const isSaving = AsyncResult.isWaiting(submitted);
  const isRecording = view.tag === 'requesting' || view.tag === 'recording';
  const isWorking = isRecording || view.tag === 'transcribing' || view.tag === 'saving';

  function check(event: FormEvent) {
    event.preventDefault();
    if (value.trim() !== '' && !isSaving) {
      submit({ target, answer: value.trim(), input: isHeard ? 'spoken' : 'typed' });
    }
  }

  return (
    <section
      aria-label={SELF_FIX_TITLE}
      className="border-line bg-surface flex flex-col gap-3 rounded-2xl border px-4.5 py-3.5"
    >
      <div className="flex flex-col gap-1">
        <span className="text-caption text-faint">{SELF_FIX_TITLE}</span>
        <span className="text-caption text-muted">{SELF_FIX_INSTRUCTION}</span>
      </div>
      <MarkedSentence
        after={prompt.context?.after}
        before={prompt.context?.before}
        words={prompt.said_words}
      />
      <HintPill label={prompt.hint_label} line={prompt.hint_line} />
      <form className="flex flex-col gap-2.5" onSubmit={check}>
        <Textarea
          aria-label={isHeard ? 'What we heard — edit if needed' : 'Your fixed sentence'}
          disabled={isSaving || isWorking}
          onChange={(event) => setDraft(event.target.value)}
          rows={2}
          value={value}
        />
        <div className="flex flex-wrap items-center gap-2">
          <Button
            disabled={value.trim() === '' || isSaving || isWorking}
            pending={isSaving}
            size="sm"
            tone="primary"
            type="submit"
          >
            Check
          </Button>
          {isRecording ? (
            <Button
              disabled={view.tag === 'requesting'}
              onClick={() => stopSelfFixSpeech(registry)}
              size="sm"
              tone="secondary"
            >
              <Square aria-hidden="true" fill="currentColor" />
              Stop recording
            </Button>
          ) : (
            <Button
              disabled={view.tag === 'busy' || isWorking || isSaving}
              onClick={() => startSelfFixSpeech(registry, target)}
              size="sm"
              tone="secondary"
            >
              <Mic aria-hidden="true" />
              Say it
            </Button>
          )}
          {(isWorking || view.tag === 'failed') && view.tag !== 'saving' && (
            <Button onClick={() => cancelSelfFixSpeech(registry)} size="sm" tone="quiet">
              Cancel
            </Button>
          )}
          {view.tag === 'failed' && view.canRetryTranscription && (
            <Button onClick={() => retrySelfFixTranscription(registry)} size="sm" tone="secondary">
              Retry transcription
            </Button>
          )}
          <Button
            disabled={isSaving || isWorking}
            onClick={() => submit({ target, answer: null, input: 'typed' })}
            size="sm"
            tone="quiet"
            type="button"
          >
            Show me
          </Button>
        </div>
      </form>
      <Status view={view} />
    </section>
  );
}
