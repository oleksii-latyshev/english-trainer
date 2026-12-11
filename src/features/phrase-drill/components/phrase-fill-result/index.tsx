import type { PhraseCard } from '@/core/phrase-drill';
import { Button } from '@/shared/ui/button';
import { fillNote } from '../../helpers/phrase-copy';
import { PhraseNote } from '../phrase-note';

type Props = { card: PhraseCard; onNext: () => void };

export function PhraseFillResult({ card, onNext }: Props) {
  const { fill, material } = card;
  if (fill === null) return null;
  const { gap } = material;
  return (
    <>
      <PhraseNote
        passed={fill.passed}
        title={fillNote(fill.answer === null, fill.passed, fill.answer, gap.answer)}
      >
        <p className="m-0 whitespace-pre-wrap" data-word-lookup>
          {gap.before}
          <b>{gap.answer}</b>
          {gap.after}
        </p>
      </PhraseNote>
      <div className="flex justify-end">
        <Button onClick={onNext} tone="primary">
          Next
        </Button>
      </div>
    </>
  );
}
