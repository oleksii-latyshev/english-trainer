import type { PhraseAnswer, PhraseCard } from '@/core/phrase-drill';
import { Button } from '@/shared/ui/button';
import {
  answerInstruction,
  USE_MISSED_NOTE,
  USE_USED_NOTE,
  usedNote,
} from '../../helpers/phrase-copy';
import { PhraseNote } from '../phrase-note';
import { SpokenAnswer } from '../spoken-answer';

type Props = {
  card: PhraseCard;
  isAnswered: boolean;
  isSaving: boolean;
  micBlockedReason: string | null;
  onAnswer: (answer: string, input: PhraseAnswer['input']) => void;
  onTryAgain: () => void;
  onNext: () => void;
};

export function PhraseUse({
  card,
  isAnswered,
  isSaving,
  micBlockedReason,
  onAnswer,
  onTryAgain,
  onNext,
}: Props) {
  const { material, use_result: result, position } = card;
  return (
    <>
      <p className="text-muted m-0">{answerInstruction(material.phrase)}</p>
      {!isAnswered && (
        <SpokenAnswer
          answerKey={`phrase-use:${position}:${result.tries}`}
          isSaving={isSaving}
          micBlockedReason={micBlockedReason}
          onAnswer={onAnswer}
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
