import { RegistryContext, useAtom } from '@effect/atom-react';
import { Effect } from 'effect';
import { type FormEvent, useContext, useId } from 'react';
import type { PhraseAnswer } from '@/core/phrase-drill';
import { Button } from '@/shared/ui/button';
import { Input } from '@/shared/ui/input';
import {
  type AnswerMode,
  answerDraftAtom,
  answerModeAtom,
  hearUseAnswer,
} from '../../model/daily-phrases';
import { DrillCapture } from '../drill-capture';

type Props = {
  answerKey: string;
  isSaving: boolean;
  micBlockedReason: string | null;
  onAnswer: (answer: string, input: PhraseAnswer['input']) => void;
};

function TypedAnswer({
  draftKey,
  mode,
  isSaving,
  onSubmit,
  onSpeak,
}: {
  draftKey: string;
  mode: Exclude<AnswerMode, 'speak'>;
  isSaving: boolean;
  onSubmit: (answer: string) => void;
  onSpeak: () => void;
}) {
  const inputId = useId();
  const [draft, setDraft] = useAtom(answerDraftAtom(draftKey));
  const answer = draft.trim();
  function submit(event: FormEvent) {
    event.preventDefault();
    if (answer !== '' && !isSaving) onSubmit(answer);
  }
  return (
    <form className="flex flex-col gap-3" onSubmit={submit}>
      <div className="flex items-end gap-3">
        <label className="flex flex-1 flex-col gap-1.5" htmlFor={inputId}>
          <span className="text-caption text-muted font-semibold">
            {mode === 'heard' ? 'What we heard — edit if needed' : 'Your answer'}
          </span>
          <Input
            autoComplete="off"
            className="h-11 w-full font-sans text-base"
            disabled={isSaving}
            id={inputId}
            onChange={(event) => setDraft(event.target.value)}
            value={draft}
          />
        </label>
        <Button disabled={answer === ''} pending={isSaving} tone="primary" type="submit">
          Check
        </Button>
      </div>
      <div className="flex justify-center">
        <Button disabled={isSaving} onClick={onSpeak} tone="quiet">
          {mode === 'heard' ? 'Say it again' : 'Speak instead'}
        </Button>
      </div>
    </form>
  );
}

export function SpokenAnswer({ answerKey, isSaving, micBlockedReason, onAnswer }: Props) {
  const registry = useContext(RegistryContext);
  const [mode, setMode] = useAtom(answerModeAtom(answerKey));
  if (mode === 'speak') {
    return (
      <>
        <DrillCapture
          blockedReason={micBlockedReason}
          target={{
            key: answerKey,
            onTranscript: (transcript) =>
              Effect.sync(() => hearUseAnswer(registry, answerKey, transcript)),
          }}
        />
        <div className="flex justify-center">
          <Button onClick={() => setMode('type')} tone="quiet">
            Type instead
          </Button>
        </div>
      </>
    );
  }
  return (
    <TypedAnswer
      draftKey={answerKey}
      isSaving={isSaving}
      mode={mode}
      onSpeak={() => setMode('speak')}
      onSubmit={(answer) => onAnswer(answer, mode === 'heard' ? 'spoken' : 'typed')}
    />
  );
}
