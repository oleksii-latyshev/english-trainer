import { useAtom } from '@effect/atom-react';
import type { PhraseCard } from '@/core/phrase-drill';
import { Button } from '@/shared/ui/button';
import { ChoiceChip } from '@/shared/ui/choice-chip';
import {
  buildInstruction,
  buildNote,
  placedAnswer,
  placedMarks,
  poolIndexes,
} from '../../helpers/phrase-copy';
import { placedWordsAtom } from '../../model/daily-phrases';
import { PhraseNote } from '../phrase-note';

function markClass(isRight: boolean | undefined): string {
  return isRight ? 'text-ok' : 'text-warn-text';
}

type Props = {
  card: PhraseCard;
  isAnswered: boolean;
  isSaving: boolean;
  onAnswer: (answer: string | null) => void;
  onNext: () => void;
};

export function PhraseBuild({ card, isAnswered, isSaving, onAnswer, onNext }: Props) {
  const { material, build } = card;
  const words = material.build_words;
  const [placed, setPlaced] = useAtom(placedWordsAtom(`${card.position}`));
  const pool = poolIndexes(words, placed);
  const isChecked = isAnswered && build !== null && build.answer !== null;
  const marks = placedMarks(words, placed, material.build_sentence);
  return (
    <>
      <p className="text-muted m-0" data-word-lookup>
        {buildInstruction(material.meaning)}
      </p>
      <ul
        aria-label="Your sentence"
        className="border-line bg-surface-2 rounded-control m-0 flex min-h-14 list-none flex-wrap items-center gap-2 border border-dashed p-3"
      >
        {placed.map((index, at) => (
          <li key={index}>
            <ChoiceChip
              className={isChecked ? markClass(marks[at]) : undefined}
              disabled={isSaving || isAnswered}
              isSelected
              onSelect={() => setPlaced(placed.filter((item) => item !== index))}
            >
              {words[index]}
            </ChoiceChip>
          </li>
        ))}
      </ul>
      {!isAnswered && (
        <ul aria-label="Words" className="m-0 flex list-none flex-wrap gap-2 p-0">
          {pool.map((index) => (
            <li key={index}>
              <ChoiceChip
                disabled={isSaving}
                isSelected={false}
                onSelect={() => setPlaced([...placed, index])}
              >
                {words[index]}
              </ChoiceChip>
            </li>
          ))}
        </ul>
      )}
      {!isAnswered && (
        <div className="flex justify-end gap-3">
          <Button disabled={isSaving} onClick={() => onAnswer(null)} tone="secondary">
            Show me
          </Button>
          <Button
            disabled={placed.length === 0}
            onClick={() => onAnswer(placedAnswer(words, placed))}
            pending={isSaving}
            tone="primary"
          >
            Check
          </Button>
        </div>
      )}
      {isAnswered && build !== null && (
        <>
          <PhraseNote passed={build.passed} title={buildNote(build.answer === null, build.passed)}>
            <p className="m-0" data-word-lookup>
              {material.build_sentence}
            </p>
          </PhraseNote>
          <div className="flex justify-end">
            <Button onClick={onNext} tone="primary">
              Next
            </Button>
          </div>
        </>
      )}
    </>
  );
}
