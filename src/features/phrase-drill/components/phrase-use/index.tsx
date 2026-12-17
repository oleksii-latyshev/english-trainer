import { RegistryContext, useAtom } from '@effect/atom-react';
import { Effect } from 'effect';
import { type FormEvent, useContext, useId } from 'react';
import type { PhraseAnswer, PhraseCard } from '@/core/phrase-drill';
import { Button } from '@/shared/ui/button';
import { Input } from '@/shared/ui/input';
import {
  answerInstruction,
  USE_MISSED_NOTE,
  USE_USED_NOTE,
  usedNote,
} from '../../helpers/phrase-copy';
import {
  type AnswerMode,
  answerDraftAtom,
  answerModeAtom,
  hearUseAnswer,
} from '../../model/daily-phrases';
import { DrillCapture } from '../drill-capture';
import { PhraseNote } from '../phrase-note';

type Props = {
  card: PhraseCard;
  isAnswered: boolean;
  isSaving: boolean;
  micBlockedReason: string | null;
  onAnswer: (answer: string, input: PhraseAnswer['input']) => void;
  onTryAgain: () => void;
  onNext: () => void;
};

function TypedUse({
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

export function PhraseUse({
  card,
  isAnswered,
  isSaving,
  micBlockedReason,
  onAnswer,
  onTryAgain,
  onNext,
}: Props) {
  const registry = useContext(RegistryContext);
  const { material, use_result: result, position } = card;
  const key = `phrase-use:${position}:${result.tries}`;
  const [mode, setMode] = useAtom(answerModeAtom(key));
  return (
    <>
      <p className="text-muted m-0">{answerInstruction(material.phrase)}</p>
      {!isAnswered && mode === 'speak' && (
        <>
          <DrillCapture
            blockedReason={micBlockedReason}
            target={{
              key,
              onTranscript: (transcript) =>
                Effect.sync(() => hearUseAnswer(registry, key, transcript)),
            }}
          />
          <div className="flex justify-center">
            <Button onClick={() => setMode('type')} tone="quiet">
              Type instead
            </Button>
          </div>
        </>
      )}
      {!isAnswered && mode !== 'speak' && (
        <TypedUse
          draftKey={key}
          isSaving={isSaving}
          mode={mode}
          onSpeak={() => setMode('speak')}
          onSubmit={(answer) => onAnswer(answer, mode === 'heard' ? 'spoken' : 'typed')}
        />
      )}
      {isAnswered && (
        <>
          {result.answer && <p className="text-muted m-0">You said: “{result.answer}”</p>}
          <PhraseNote passed={result.used} title={usedNote(material.phrase, result.used)}>
            <span className="text-caption text-muted">
              {result.used ? USE_USED_NOTE : USE_MISSED_NOTE}
            </span>
          </PhraseNote>
          <div className="flex justify-end gap-3">
            {!result.used && !result.done && (
              <Button onClick={onTryAgain} tone="secondary">
                Try again
              </Button>
            )}
            <Button onClick={onNext} pending={isSaving} tone="primary">
              Next
            </Button>
          </div>
        </>
      )}
    </>
  );
}
