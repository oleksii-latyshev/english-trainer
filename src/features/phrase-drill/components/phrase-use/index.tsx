import { RegistryContext, useAtom } from '@effect/atom-react';
import { type FormEvent, useContext, useId } from 'react';
import type { PhraseCard } from '@/core/phrase-drill';
import { Button } from '@/shared/ui/button';
import { Input } from '@/shared/ui/input';
import {
  answerInstruction,
  USE_MISSED_NOTE,
  USE_USED_NOTE,
  usedNote,
} from '../../helpers/phrase-copy';
import { answerDraftAtom, isTypingUseAtom, saveDailyPhraseAnswer } from '../../model/daily-phrases';
import { DrillCapture } from '../drill-capture';
import { PhraseNote } from '../phrase-note';

type Props = {
  card: PhraseCard;
  isAnswered: boolean;
  isSaving: boolean;
  micBlockedReason: string | null;
  onTypedAnswer: (answer: string) => void;
  onTryAgain: () => void;
  onNext: () => void;
};

function TypedUse({
  draftKey,
  isSaving,
  onSubmit,
}: {
  draftKey: string;
  isSaving: boolean;
  onSubmit: (answer: string) => void;
}) {
  const inputId = useId();
  const [draft, setDraft] = useAtom(answerDraftAtom(draftKey));
  const answer = draft.trim();
  function submit(event: FormEvent) {
    event.preventDefault();
    if (answer !== '' && !isSaving) onSubmit(answer);
  }
  return (
    <form className="flex items-end gap-3" onSubmit={submit}>
      <label className="flex flex-1 flex-col gap-1.5" htmlFor={inputId}>
        <span className="text-caption text-muted font-semibold">Your answer</span>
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
    </form>
  );
}

export function PhraseUse({
  card,
  isAnswered,
  isSaving,
  micBlockedReason,
  onTypedAnswer,
  onTryAgain,
  onNext,
}: Props) {
  const registry = useContext(RegistryContext);
  const { material, use_result: result, position } = card;
  const key = `phrase-use:${position}:${result.tries}`;
  const [isTyping, setIsTyping] = useAtom(isTypingUseAtom(`${position}`));
  return (
    <>
      <p className="text-muted m-0" data-word-lookup>
        {answerInstruction(material.phrase)}
      </p>
      {!isAnswered && !isTyping && (
        <>
          <DrillCapture
            blockedReason={micBlockedReason}
            target={{
              key,
              onTranscript: (transcript) =>
                saveDailyPhraseAnswer(registry, {
                  position,
                  stage: 'use',
                  answer: transcript,
                  input: 'spoken',
                }),
            }}
          />
          <div className="flex justify-center">
            <Button onClick={() => setIsTyping(true)} tone="quiet">
              Type instead
            </Button>
          </div>
        </>
      )}
      {!isAnswered && isTyping && (
        <TypedUse draftKey={key} isSaving={isSaving} onSubmit={onTypedAnswer} />
      )}
      {isAnswered && (
        <>
          {result.answer && (
            <p className="text-muted m-0" data-word-lookup>
              You said: “{result.answer}”
            </p>
          )}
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
