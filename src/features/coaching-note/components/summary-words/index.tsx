import { RegistryContext } from '@effect/atom-react';
import { Volume2 } from 'lucide-react';
import { useContext } from 'react';
import { createPlayback } from '@/core/speech';
import { Button } from '@/shared/ui/button';
import { takenLine } from '../../helpers/taken-line';
import type { DebriefWord } from '../../types';

type Props = {
  words: readonly DebriefWord[];
  taken: readonly DebriefWord[];
  isRich: boolean;
  title: string;
};

function WordItem({ word, isRich }: { word: DebriefWord; isRich: boolean }) {
  const registry = useContext(RegistryContext);
  return (
    <li className="flex flex-col gap-0.5">
      <span className="text-body text-foreground font-semibold wrap-anywhere">{word.phrase}</span>
      <span className="text-caption text-muted leading-copy">{word.meaning}</span>
      {isRich && (
        <span className="flex flex-wrap items-center gap-2">
          <span className="text-caption text-faint leading-copy" data-word-lookup>
            {word.example}
          </span>
          <Button
            onClick={() => void createPlayback(registry).play(word.example)}
            size="sm"
            tone="quiet"
          >
            <Volume2 aria-hidden="true" />
            Hear it
          </Button>
        </span>
      )}
    </li>
  );
}

export function SummaryWords({ words, taken, isRich, title }: Props) {
  return (
    <>
      <div className="flex items-center gap-2">
        <h3 className="text-body m-0 font-semibold">{title}</h3>
        {words.length > 0 && (
          <span className="text-caption text-faint" role="status">
            {takenLine(taken.length, words.length)}
          </span>
        )}
      </div>
      {taken.length === 0 ? (
        <p className="text-caption text-muted m-0">
          {words.length === 0
            ? 'No new words came out of this conversation.'
            : 'You did not take any words. You can go back and take some.'}
        </p>
      ) : (
        <ul className="m-0 flex list-none flex-col gap-2 p-0">
          {taken.map((word) => (
            <WordItem isRich={isRich} key={`${word.sequence}:${word.phrase}`} word={word} />
          ))}
        </ul>
      )}
    </>
  );
}
